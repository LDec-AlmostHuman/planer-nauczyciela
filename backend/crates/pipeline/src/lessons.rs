//! Lessons task helpers: clean-up, pad/truncate, the teacher's fixed topics, mock codes. The
//! run itself (in parts of a few lessons) is `lessons_run`.

use domain::generation::{ClassContext, LessonDraft};

/// Pad with review lessons or truncate to `n`. `readings`: the class's podstawa's reading lists
/// (Phase 25 B3), whose codes a lesson may keep besides the catalogue's.
pub fn fit(
    mut list: Vec<LessonDraft>,
    n: usize,
    unit_title: &str,
    readings: &[domain::plan::readings::ReadingGroup],
) -> Vec<LessonDraft> {
    let listed = crate::prompts_readings::codes(readings);
    list.retain(|l| !l.topic.trim().is_empty());
    for l in &mut list {
        // Requirement tags are checked like a teacher's edit; invalid sets are dropped.
        if !domain::plan::valid_requirements(&l.requirements) {
            l.requirements.clear();
        }
        // Culture references: short, at most four (Phase 16).
        l.culture_refs.retain(|r| !r.trim().is_empty());
        l.culture_refs.truncate(4);
        // Only catalogue codes and the class's lists' are kept (the model may invent others).
        l.reading = l
            .reading
            .take()
            .filter(|c| catalog::readings::reading(c).is_some() || listed.contains(&c.as_str()));
    }
    list.truncate(n);
    let mut k = 1;
    while list.len() < n {
        list.push(LessonDraft {
            topic: format!("{unit_title} - powtórzenie i utrwalenie ({k})"),
            objectives: vec!["Uczeń utrwala i porządkuje wiadomości z działu".into()],
            activities: "Powtórzenie w formie zadań i pytań, omówienie trudności.".into(),
            homework: None,
            reading: None,
            requirements: vec![],
            culture_refs: vec![],
            continues: false,
        });
        k += 1;
    }
    list
}

/// Phase 16: no homework unless the class profile says the teacher sets it.
pub fn finish(mut list: Vec<LessonDraft>, c: &ClassContext) -> Vec<LessonDraft> {
    if !c.homework {
        for l in &mut list {
            l.homework = None;
        }
    }
    list
}

/// Phase 22 (C3): a lesson that continues the topic before takes that topic; the plan's first
/// lesson starts a topic and no topic has more than four hours (`domain::plan::blocks`).
pub fn blocks(list: &mut [LessonDraft]) {
    let mut cont: Vec<bool> = list.iter().map(|l| l.continues).collect();
    domain::plan::blocks::fix(&mut cont, &[]);
    for i in 0..list.len() {
        list[i].continues = cont[i];
        if cont[i] {
            list[i].topic = list[i - 1].topic.clone();
        }
    }
}

/// Prompt note for topics fixed by the teacher's rozkład (Phase 17); empty when none. Phase 22
/// (C3): the further hours of a topic are marked, so each hour gets its own goals and course.
pub fn fixed_topics(topics: &[String], conts: &[bool]) -> String {
    if topics.is_empty() {
        return String::new();
    }
    let list: Vec<String> = topics
        .iter()
        .enumerate()
        .map(|(i, t)| {
            if conts.get(i).copied().unwrap_or(false) {
                format!(
                    "{}. {t} (kolejna godzina tego tematu - continues = true)",
                    i + 1
                )
            } else {
                format!("{}. {t}", i + 1)
            }
        })
        .collect();
    format!(
        "\n\nTematy lekcji ustalił nauczyciel w swoim rozkładzie materiału. Zachowaj je dokładnie, \
w tej kolejności, i rozpisz każdą z tych lekcji (lekcje ćwiczeń, utrwalenia i zaliczenia również):\n{}",
        list.join("\n")
    )
}

/// The teacher's topics always win over the model's wording (Phase 17).
pub fn keep_topics(mut list: Vec<LessonDraft>, topics: &[String]) -> Vec<LessonDraft> {
    for (l, t) in list.iter_mut().zip(topics) {
        l.topic = t.clone();
    }
    list
}

/// Podstawa codes starting at the unit's first lesson (mock tags only).
pub fn rotated_codes(c: &ClassContext, first_seq: u32) -> Vec<String> {
    let mut codes: Vec<String> = c.podstawa.iter().map(|r| r.code.clone()).collect();
    if !codes.is_empty() {
        let k = (first_seq.saturating_sub(1) as usize) % codes.len();
        codes.rotate_left(k);
    }
    codes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(t: &str) -> LessonDraft {
        LessonDraft {
            topic: t.into(),
            objectives: vec![],
            activities: String::new(),
            homework: None,
            reading: None,
            requirements: vec![],
            culture_refs: vec![],
            continues: false,
        }
    }

    #[test]
    fn test_fixed_topics_are_kept_and_listed_in_the_prompt() {
        let topics = vec!["Czym są dane?".to_string(), "Zaliczenie".to_string()];
        let kept = keep_topics(vec![l("Inny temat"), l("Też inny")], &topics);
        assert_eq!(kept[0].topic, "Czym są dane?");
        assert_eq!(kept[1].topic, "Zaliczenie");
        assert!(fixed_topics(&topics, &[]).contains("1. Czym są dane?\n2. Zaliczenie"));
        assert_eq!(fixed_topics(&[], &[]), "");
        let two = vec!["Dane".to_string(), "Dane".to_string()];
        assert!(fixed_topics(&two, &[false, true]).contains("2. Dane (kolejna godzina"));
    }

    #[test]
    fn test_a_continuation_takes_the_topic_before() {
        let mut list: Vec<LessonDraft> = ["A", "B", "C", "D", "E", "F", "G"].map(l).into();
        for i in [0, 2, 3, 4, 5, 6] {
            list[i].continues = true;
        }
        blocks(&mut list);
        let topics: Vec<&str> = list.iter().map(|x| x.topic.as_str()).collect();
        // The first lesson starts a topic; B..F would be five hours, so F starts a topic of its
        // own, which G continues.
        assert_eq!(topics, ["A", "B", "B", "B", "B", "F", "F"]);
        assert!(!list[0].continues && !list[5].continues && list[6].continues);
    }

    #[test]
    fn test_fit_pads_and_truncates() {
        assert_eq!(fit(vec![l("a")], 3, "Dział", &[]).len(), 3);
        assert_eq!(fit(vec![l("a"), l("b"), l("c")], 2, "Dział", &[]).len(), 2);
        assert_eq!(fit(vec![l(" "), l("b")], 1, "Dział", &[])[0].topic, "b");
    }
}
