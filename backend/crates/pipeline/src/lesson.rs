//! Phase 16 (the pilot teacher): one lesson for the teacher's new topic - goals, course, requirements and
//! culture references fitted to it, in the context of the unit. The topic stays the teacher's.

use crate::lesson_steps::RawLesson;
use crate::requirements_map::{run_map, tags};
use crate::{ATTEMPTS, PipelineError, lessons, prompts};
use domain::generation::Usage;
use domain::lesson_suggest::{LessonSuggestResult, LessonSuggestTask};
use llm::{Hint, Provider, Request, Tier};

fn user(t: &LessonSuggestTask) -> String {
    let unit = t.outline.units.iter().find(|u| u.index == t.unit_index);
    format!(
        "Klasa:\n{}\nPolecenie nauczyciela do planu roku:\n\"\"\"\n{}\n\"\"\"\n\n\
Dział {}: {}\nCele działu: {}\nInne lekcje działu: {}\n\n\
Nauczyciel zmienił temat lekcji nr {} na: \"{}\".\n\
Przygotuj tę jedną lekcję (45 minut) dla nowego tematu: 2-4 cele operacyjne (\"Uczeń ...\"). {}{}{}\
W polu topic przepisz dokładnie temat nauczyciela.{} Pole reading ustaw na null.",
        prompts::base_facts(&t.context),
        t.prompt.trim(),
        t.unit_index,
        unit.map(|u| u.title.as_str()).unwrap_or_default(),
        unit.map(|u| u.goals.join("; ")).unwrap_or_default(),
        t.neighbours.join("; "),
        t.seq,
        t.topic.trim(),
        crate::lesson_steps::STEPS_RULE,
        prompts::lesson_extras(&t.context),
        prompts::CULTURE_REFS,
        // With a podstawa the requirements are matched afterwards (`requirements_map`).
        if t.context.podstawa.is_empty() {
            format!(
                " W polu requirements podaj 1-3 wymagania podstawy programowej z etapem introduce, practice lub check. {}",
                crate::prompts_podstawa::codes_rule(&t.context.podstawa)
            )
        } else {
            String::new()
        },
    )
}

/// Run the single-lesson suggestion; the result is cleaned like generated lessons.
pub async fn run_lesson(
    p: &Provider,
    t: &LessonSuggestTask,
) -> Result<LessonSuggestResult, PipelineError> {
    let req = Request {
        tier: Tier::Lessons,
        system: prompts::SYSTEM.into(),
        user: user(t),
        schema: crate::lesson_steps::lesson_schema(t.context.podstawa.is_empty()),
        max_tokens: 3_000,
        hint: Hint::Lesson {
            topic: t.topic.clone(),
            codes: lessons::rotated_codes(&t.context, t.seq),
        },
    };
    let mut usage = Usage::default();
    for attempt in 1..=ATTEMPTS {
        let c = p.complete(&req).await?;
        usage.input_tokens += c.input_tokens;
        usage.output_tokens += c.output_tokens;
        let parsed = serde_json::from_str::<RawLesson>(&c.text).map(RawLesson::into_draft);
        match parsed {
            Ok(mut draft) if !draft.activities.trim().is_empty() => {
                draft.topic = t.topic.trim().to_string();
                // One lesson's suggestion sets no reading (its prompt says null).
                let mut list = lessons::fit(vec![draft], 1, t.topic.trim(), &[]);
                list = lessons::finish(list, &t.context);
                let mut lesson = list.remove(0);
                if let Some(unit) = t.outline.units.iter().find(|u| u.index == t.unit_index)
                    && !t.context.podstawa.is_empty()
                {
                    let (codes, u) =
                        run_map(p, &t.context, unit, std::slice::from_ref(&lesson)).await?;
                    usage.input_tokens += u.input_tokens;
                    usage.output_tokens += u.output_tokens;
                    let topics = [lesson.topic.clone()];
                    lesson.requirements = tags(&topics, &codes, &t.context.podstawa).remove(0);
                }
                return Ok(LessonSuggestResult { lesson, usage });
            }
            Ok(_) => tracing::warn!(attempt, "lesson suggestion without a course"),
            Err(e) => tracing::warn!(attempt, error = %e, "lesson suggestion rejected"),
        }
    }
    Err(PipelineError::Invalid("no usable lesson".into()))
}

#[cfg(test)]
mod tests {
    use super::run_lesson;
    use domain::generation::{ClassContext, Outline, Unit};
    use domain::lesson_suggest::LessonSuggestTask;
    use llm::Provider;

    fn task(homework: bool) -> LessonSuggestTask {
        let unit = Unit {
            index: 1,
            title: "Romantyzm".into(),
            lessons: 3,
            goals: vec!["Cel".into()],
            milestone: None,
            from_seq: 1,
            to_seq: 3,
            from_period: 1,
            to_period: 1,
        };
        LessonSuggestTask {
            context: ClassContext {
                subject: "polski".into(),
                subject_name: None,
                school_type: "liceum".into(),
                study_form: "dzienna".into(),
                grade: 4,
                qualification: None,
                profile: None,
                school_year: "2026/2027".into(),
                graduating: true,
                first_date: chrono::NaiveDate::from_ymd_opt(2026, 9, 1).unwrap(),
                last_date: chrono::NaiveDate::from_ymd_opt(2027, 4, 30).unwrap(),
                slot_periods: vec![1, 1, 1],
                period_kind: "week".into(),
                profile_kind: Some("medyczny".into()),
                extended: true,
                homework,
                podstawa: vec![],
                podstawa_sections: vec![],
                podstawa_readings: vec![],
                podstawa_this_year: false,
            },
            prompt: "Plan".into(),
            outline: Outline {
                summary: "S".into(),
                units: vec![unit],
            },
            unit_index: 1,
            seq: 2,
            topic: "  Bohater romantyczny w popkulturze ".into(),
            neighbours: vec!["Lekcja 1".into()],
        }
    }

    #[tokio::test]
    async fn test_suggestion_keeps_topic_and_drops_homework_unless_set() {
        let r = run_lesson(&Provider::Mock, &task(false)).await.unwrap();
        assert_eq!(r.lesson.topic, "Bohater romantyczny w popkulturze");
        assert!(r.lesson.homework.is_none());
        assert!(!r.lesson.culture_refs.is_empty());
        assert!(!r.lesson.objectives.is_empty());
    }

    #[test]
    fn test_prompt_carries_profile_scope_and_no_homework() {
        let u = super::user(&task(false));
        assert!(u.contains("medyczny") && u.contains("rozszerzony"));
        assert!(u.contains("Nie zadawaj pracy domowej"));
        assert!(super::user(&task(true)).contains("pracę domową tylko wtedy"));
    }
}
