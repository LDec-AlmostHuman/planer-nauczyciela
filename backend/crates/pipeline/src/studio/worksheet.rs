//! 2026-12-15 (the sample lesson of build 060): the worksheet's parts and its time. Asked for 10-12
//! tasks "A 3-4, B 4-5, C 2-3", Bielik wrote two, two and six: 90 minutes of homework, 120 minutes
//! of tasks for a lesson with 30 minutes for work. It follows a grammar's counts, not a prompt's
//! (`schemas::material_counted`), so the usual worksheet is asked for in three lists of their own,
//! like the full note in its sections (`note.rs`), and the request says how many minutes there are.

use domain::studio::{MaterialTask, WorksheetTask};
use serde_json::{Map, Value, json};

/// The lists, their part, and how many tasks (his 10-12 together).
const PARTS: [(&str, &str, u32, u32); 3] = [
    ("czesc_a", "A", 3, 4),
    ("czesc_b", "B", 4, 5),
    ("czesc_c", "C", 3, 3),
];
/// With less time than this for work, parts A and B have the fewest tasks: nine in 25 minutes left
/// two or three minutes for each.
const ENOUGH_TIME: u16 = 35;
/// Part C as homework, in minutes.
const HOME: u16 = 30;
/// The shortest time a task is given when the plan is fitted into the lesson.
const SHORTEST: u16 = 2;

/// What the prompt adds where the schema has the three lists.
pub(super) fn ask(task: &MaterialTask) -> String {
    let (a, b) = if short(task) {
        ("3", "4")
    } else {
        ("3-4", "4-5")
    };
    format!(
        "\nW tym formacie zadania są w trzech osobnych listach (zamiast listy tasks i pola part): czesc_a - {a} zadania \
podstawowe, czesc_b - {b} zadania na danych, czesc_c - 3 zadania rozszerzające lub do domu. Każde zadanie ćwiczy coś innego i ma \
wszystkie dane potrzebne do rozwiązania."
    )
}

fn short(task: &MaterialTask) -> bool {
    (1..ENOUGH_TIME).contains(&task.proposal.work_minutes())
}

/// The fewest tasks in the lists of a lesson with little time for work.
pub(super) fn fewer(task: &MaterialTask, schema: &mut Value) {
    for (list, _, min, _) in PARTS {
        if short(task) && schema["properties"].get(list).is_some() {
            schema["properties"][list]["maxItems"] = json!(min);
        }
    }
}

/// The worksheet's `properties` with the three lists in place of `tasks`.
pub(super) fn fields(worksheet: &mut Value) {
    let mut task = worksheet["properties"]["tasks"]["items"].clone();
    if let Some(p) = task["properties"].as_object_mut() {
        p.remove("part");
    }
    if let Some(r) = task["required"].as_array_mut() {
        r.retain(|k| k != "part");
    }
    let mut props = Map::new();
    props.insert("title".into(), worksheet["properties"]["title"].clone());
    for (list, _, min, max) in PARTS {
        props.insert(
            list.into(),
            json!({ "type": "array", "minItems": min, "maxItems": max, "items": task }),
        );
    }
    worksheet["required"] = props.keys().map(|k| json!(k)).collect();
    worksheet["properties"] = Value::Object(props);
}

/// The three lists joined into the worksheet's `tasks`; a worksheet that has the list stays as it
/// is (another wzór, "Popraw", a pasted chat answer).
pub(super) fn joined(v: &mut Value) {
    let Some(sheet) = v.as_object_mut().filter(|w| !w.contains_key("tasks")) else {
        return;
    };
    let mut tasks = Vec::new();
    for (list, part, ..) in PARTS {
        if let Some(Value::Array(of_part)) = sheet.remove(list) {
            tasks.extend(of_part.into_iter().map(|mut t| {
                if let Some(t) = t.as_object_mut() {
                    t.insert("part".into(), json!(part));
                }
                t
            }));
        }
    }
    if !tasks.is_empty() {
        sheet.insert("tasks".into(), Value::Array(tasks));
    }
}

/// How many minutes the tasks may take, for the prompt (nothing without the proposal's phases).
pub(super) fn time(task: &MaterialTask) -> String {
    let work = task.proposal.work_minutes();
    if task.kind != "worksheet" || work == 0 {
        return String::new();
    }
    format!(
        "\nCzas: na pracę uczniów w tej lekcji jest {work} minut. Suma minut (minutes) wszystkich zadań z części A i B razem nie \
może być większa niż {work}, więc większość z nich to zadania na 3-5 minut. Część C jako praca domowa: razem najwyżej {HOME} minut."
    )
}

/// The minutes fitted into the time there is. A model's minutes are round numbers per task (5, 10,
/// 15) that nobody added up, so a sum somewhat too big is shared out again in proportion. A plan
/// that would need less than half of its time is left alone: then there really are too many tasks,
/// and the check tells the teacher.
pub(super) fn fit_time(work: u16, v: &mut Value) {
    if work == 0 {
        return;
    }
    let Some(tasks) = v.get_mut("tasks").and_then(Value::as_array_mut) else {
        return;
    };
    for (home, limit) in [(false, work), (true, HOME)] {
        let mut part: Vec<&mut Value> = tasks
            .iter_mut()
            .filter(|t| {
                matches!(
                    (home, t["part"].as_str()),
                    (true, Some("C")) | (false, Some("A" | "B"))
                )
            })
            .collect();
        let planned: Vec<u16> = part
            .iter()
            .map(|t| {
                serde_json::from_value::<WorksheetTask>((**t).clone()).map_or(0, |t| t.minutes)
            })
            .collect();
        for (t, m) in part.iter_mut().zip(shared(&planned, limit)) {
            t["minutes"] = json!(m);
        }
    }
}

/// `planned` in proportion to fit `limit`; unchanged when it fits or is more than twice too much.
fn shared(planned: &[u16], limit: u16) -> Vec<u16> {
    let total: u32 = planned.iter().map(|m| u32::from(*m)).sum();
    let limit = u32::from(limit);
    if total <= limit || total > limit * 2 {
        return planned.to_vec();
    }
    let mut out: Vec<u16> = planned
        .iter()
        .map(|m| ((u32::from(*m) * limit / total) as u16).max(SHORTEST.min(*m)))
        .collect();
    // The shortest time may have brought it over again: the longest tasks give it back.
    while out.iter().map(|m| u32::from(*m)).sum::<u32>() > limit {
        match out.iter_mut().max() {
            Some(longest) if *longest > SHORTEST => *longest -= 1,
            _ => return planned.to_vec(),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_three_lists_become_the_worksheets_tasks() {
        let mut schema = super::super::schemas::material("worksheet");
        fields(&mut schema);
        assert_eq!(
            schema["required"],
            json!(["title", "czesc_a", "czesc_b", "czesc_c"])
        );
        assert_eq!(schema["properties"]["czesc_c"]["maxItems"], 3);
        let item = &schema["properties"]["czesc_a"]["items"];
        assert!(item["properties"].get("part").is_none());
        assert!(
            !item["required"]
                .as_array()
                .unwrap()
                .contains(&json!("part"))
        );

        let mut v = json!({ "title": "K", "czesc_a": [{ "n": 1 }], "czesc_b": [{ "n": 2 }, { "n": 3 }], "czesc_c": [{ "n": 4 }] });
        joined(&mut v);
        assert_eq!(
            v,
            json!({ "title": "K", "tasks": [{ "n": 1, "part": "A" }, { "n": 2, "part": "B" }, { "n": 3, "part": "B" }, { "n": 4, "part": "C" }] })
        );
        let before = v.clone();
        joined(&mut v);
        assert_eq!(v, before, "a list of tasks stays as it is");
    }

    #[test]
    fn test_the_minutes_fit_the_time_for_work() {
        assert_eq!(shared(&[5, 5, 10], 30), [5, 5, 10], "it fits");
        assert_eq!(shared(&[5, 5, 10, 10, 10, 10], 30), [3, 3, 6, 6, 6, 6]);
        assert_eq!(
            shared(&[15; 6], 30),
            [15; 6],
            "too many tasks, the check says so"
        );
        let many = shared(&[2, 2, 2, 2, 10, 10, 12], 30);
        assert_eq!(many.iter().sum::<u16>(), 30);
        assert!(many.iter().all(|m| *m >= 2), "{many:?}");
    }

    #[test]
    fn test_homework_has_its_own_time() {
        let t = |part: &str, minutes: u16| json!({ "kind": "guided", "instruction": "Z", "part": part, "minutes": minutes });
        let mut v = json!({ "tasks": [t("A", 10), t("B", 30), t("C", 20), t("C", 20)] });
        fit_time(30, &mut v);
        let minutes: Vec<u64> = v["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["minutes"].as_u64().unwrap())
            .collect();
        assert_eq!(minutes, [7, 22, 15, 15]);
    }
}
