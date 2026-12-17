//! Phase 23 Stage 2 (H7): the demo class's homework - register numbers sharing one demo PIN, a
//! sprawdzian loaded exactly as the teacher's "Wczytaj egzamin" loads it
//! (`domain::homework::exam::parse`), given two days before the seed, and fictional pupils' works
//! handed in the day before: one graded and returned, one with the assistant's draft, the rest
//! waiting - so the review, the pupil's returned grade and the CSV can be shown in the live demo,
//! the manual and the static demo without a class. Grades and drafts go through the same
//! `grading::fit` and `total` as the app's own, so they are stored exactly as the app stores them.
//! A loaded exam has no grading scale (only a pack's sprawdzian brings one), so - as in the app -
//! the assistant's draft has no mark and the returned grade carries the mark the teacher typed.

use crate::seed_adaptation::keep_version;
use anyhow::{Context, Result, ensure};
use chrono::{DateTime, Duration, Utc};
use db::adapt::versions::Of;
use domain::adapt::task_version::{OwnTask, apply, check_all, materials, source};
use domain::homework::grading::{self, GradeDraft};
use domain::homework::task::{self, Built, Checked};
use domain::homework::{answers, exam, seat, window};
use domain::studio::GradeStep;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The demo JSON's `homework` (none: the class has no numbers and no homework).
#[derive(Deserialize, Default)]
pub struct DemoHomework {
    #[serde(default)]
    homework: Option<Seed>,
}

#[derive(Deserialize)]
struct Seed {
    /// Register numbers 1..=seats.
    seats: i16,
    /// One PIN for every number of the fictional class (the manual gives it).
    pin: String,
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    title: String,
    /// The text as a teacher would paste it into "Wczytaj egzamin".
    exam: String,
    /// Days from the seed: opens (negative: in the past) and closes.
    opens_days: i64,
    closes_days: i64,
    #[serde(default)]
    minutes: Option<i16>,
    #[serde(default)]
    block_paste: bool,
    /// Step A5: "Dostosuj do uczniów" with the minutes added for "więcej czasu".
    #[serde(default)]
    adapt: bool,
    #[serde(default)]
    extra_minutes: Option<i16>,
    #[serde(default)]
    versions: Vec<Version>,
    #[serde(default)]
    works: Vec<Work>,
}

/// A pupil's version of the tasks.
#[derive(Deserialize)]
struct Version {
    number: i16,
    approved: bool,
    tasks: Vec<OwnTask>,
}

#[derive(Deserialize)]
struct Work {
    number: i16,
    /// Hours before the seed the pupil started.
    started_hours: i64,
    /// Minutes until the pupil handed in.
    took_minutes: i64,
    /// As the pupil's page sends them: `{"1": 0, "2": "text"}` (a choice: the option's index).
    answers: Value,
    /// The teacher's grade, returned to the pupil.
    #[serde(default)]
    returned: Option<GradeDraft>,
    /// The mark the teacher typed for the returned grade (a loaded exam has no scale).
    #[serde(default)]
    mark: Option<String>,
    /// The assistant's draft, waiting for the teacher.
    #[serde(default)]
    draft: Option<GradeDraft>,
}

/// The homework as "Wczytaj egzamin" makes it, with the title the teacher sets.
fn build(item: &Item) -> Result<Built> {
    let mut b = exam::parse(&item.exam);
    b.title = item.title.clone();
    task::validate(&b).map_err(|e| anyhow::anyhow!("demo homework {}: {e}", item.title))?;
    Ok(b)
}

/// A work as the app keeps it: the group, the answers kept, the automatic check.
struct Prepared {
    variant: String,
    answers: Map<String, Value>,
    checked: Vec<Checked>,
    items: Vec<grading::GradeItem>,
    max: u32,
}

fn prepare(b: &Built, w: &Work) -> Result<Prepared> {
    let v = b
        .variants
        .get(task::variant_for(w.number, b.variants.len()))
        .context("demo homework: no group")?;
    let key = b
        .key
        .iter()
        .find(|k| k.name == v.name)
        .map_or(&[][..], |k| k.items.as_slice());
    let answers = answers::clean(&v.tasks, &w.answers);
    let given = w.answers.as_object().map_or(0, Map::len);
    ensure!(
        answers.len() == given,
        "demo work {}: an answer is out of range",
        w.number
    );
    let checked = task::check(&v.tasks, key, &answers);
    let items = grading::items(&v.tasks, key, &answers, &checked);
    Ok(Prepared {
        variant: v.name.clone(),
        max: task::max_points(&v.tasks),
        answers,
        checked,
        items,
    })
}

/// A grade fitted to the tasks: `(feedback, mark, {notes, points, total})` - the teacher's saved
/// form (`routes::homework::review`).
fn graded(p: &Prepared, g: &GradeDraft, scale: &[GradeStep]) -> (String, Option<String>, Value) {
    let fitted = grading::fit(g.clone(), &p.items, &p.checked);
    let (total, mark) = grading::total(&fitted, p.max, scale);
    let notes: Map<String, Value> = fitted
        .tasks
        .iter()
        .filter(|t| !t.note.is_empty())
        .map(|t| (t.n.to_string(), json!(t.note)))
        .collect();
    let points: Map<String, Value> = fitted
        .tasks
        .iter()
        .map(|t| (t.n.to_string(), json!(t.points)))
        .collect();
    let view = json!({ "notes": notes, "points": points, "total": total });
    (fitted.feedback, mark, view)
}

/// The assistant's draft as `review_ai` keeps it.
fn drafted(p: &Prepared, g: &GradeDraft, scale: &[GradeStep]) -> Value {
    let (feedback, mark, view) = graded(p, g, scale);
    json!({ "feedback": feedback, "mark": mark, "notes": view["notes"], "points": view["points"], "total": view["total"] })
}

/// The version's tasks, checked like a model's answer.
fn version(b: &Built, v: &Version) -> Result<Value> {
    let g = task::variant_for(v.number, b.variants.len());
    let tasks = &b.variants[g].tasks;
    let only: Vec<u16> = tasks.iter().map(|t| t.n).collect();
    check_all(&source(tasks, &b.key[g].items, true, &only), &v.tasks)
        .map_err(|e| anyhow::anyhow!("demo version {}: {e}", v.number))?;
    Ok(materials(&v.tasks))
}

/// The class's register numbers, all with the demo's PIN.
pub async fn seats(
    tx: &mut sqlx::PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    demo: &DemoHomework,
) -> Result<()> {
    let Some(s) = &demo.homework else {
        return Ok(());
    };
    let pin = seat::normalize_pin(&s.pin).context("demo homework pin")?;
    let hash = api::auth::password::hash(&pin).context("hash")?;
    for n in 1..=s.seats {
        ensure!(seat::valid_number(n), "demo seats: {n}");
        db::homework::seats::add(tx, school_id, class_id, n, &hash).await?;
    }
    Ok(())
}

/// Seed the class's homework, its versions and works (after `seats` and the pupils' profiles);
/// returns how many works.
pub async fn seed(
    tx: &mut sqlx::PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    teacher_id: Uuid,
    demo: &DemoHomework,
) -> Result<usize> {
    let Some(s) = &demo.homework else {
        return Ok(0);
    };
    let now = Utc::now();
    let profiles = db::adapt::profiles::of_class(tx, class_id).await?;
    let mut works = 0;
    for item in &s.items {
        let b = build(item)?;
        let (opens, closes) = (
            now + Duration::days(item.opens_days),
            now + Duration::days(item.closes_days),
        );
        ensure!(opens < closes, "demo homework {}: window", item.title);
        let content = serde_json::to_value(b.content())?;
        let key = serde_json::to_value(&b.key)?;
        let new = db::homework::assignments::NewHomework {
            school_id,
            class_id,
            design_id: None,
            source: "exam",
            title: &b.title,
            content: &content,
            answer_key: &key,
            minutes: item.minutes,
            adapt: item.adapt,
            extra_minutes: item.extra_minutes,
            created_by: teacher_id,
        };
        let h = db::homework::assignments::create(tx, &new).await?;
        let changes = db::homework::assignments::Changes {
            title: &b.title,
            content: &content,
            answer_key: &key,
            opens_at: Some(opens),
            closes_at: Some(closes),
            minutes: item.minutes,
            block_paste: item.block_paste,
            adapt: item.adapt,
            extra_minutes: item.extra_minutes,
        };
        db::homework::assignments::update(tx, h.id, &changes).await?;
        db::homework::assignments::set_given(tx, h.id, Some(opens)).await?;
        for v in &item.versions {
            let p = profiles
                .iter()
                .find(|p| p.number == v.number)
                .context("demo version: no such number")?;
            let of = Of::Homework(h.id);
            keep_version(tx, school_id, of, p, &version(&b, v)?, v.approved).await?;
        }
        for w in &item.works {
            put_work(tx, school_id, h.id, class_id, item, &b, w, now).await?;
            works += 1;
        }
    }
    Ok(works)
}

#[allow(clippy::too_many_arguments)]
async fn put_work(
    tx: &mut sqlx::PgConnection,
    school_id: Uuid,
    homework_id: Uuid,
    class_id: Uuid,
    item: &Item,
    b: &Built,
    w: &Work,
    now: DateTime<Utc>,
) -> Result<()> {
    let seat = db::homework::seats::by_number(tx, class_id, w.number)
        .await?
        .with_context(|| format!("demo work: no number {}", w.number))?;
    let p = prepare(b, w)?;
    let started = now - Duration::hours(w.started_hours);
    let closes = now + Duration::days(item.closes_days);
    // As "Rozpocznij" does: added time, and the pupil's own words for the tasks.
    let more = db::adapt::profiles::of_seat(tx, seat.id)
        .await?
        .is_some_and(|p| p.needs.iter().any(|n| n == "more_time"));
    let extra = item
        .extra_minutes
        .filter(|_| item.adapt && more)
        .unwrap_or(0);
    let closes = closes + Duration::minutes(extra.into());
    let due = window::due_at(started, closes, item.minutes.map(|m| m + extra));
    let g = task::variant_for(w.number, b.variants.len());
    let own = item
        .versions
        .iter()
        .find(|v| item.adapt && v.approved && v.number == w.number)
        .map(|v| json!(apply(&b.variants[g].tasks, &v.tasks)));
    let handed = started + Duration::minutes(w.took_minutes);
    ensure!(
        handed <= due && handed < now,
        "demo work {}: handed in after its deadline",
        w.number
    );
    let sub = db::homework::submissions::start_at(
        tx,
        school_id,
        homework_id,
        seat.id,
        &p.variant,
        (started, due),
        own.as_ref(),
    )
    .await?;
    db::homework::submissions::save(tx, sub.id, &Value::Object(p.answers.clone()), handed).await?;
    db::homework::submissions::submit(tx, sub.id, handed, &json!(p.checked)).await?;
    if let Some(g) = &w.draft {
        db::homework::submissions::set_draft(tx, sub.id, &drafted(&p, g, &b.scale)).await?;
    }
    if let Some(g) = &w.returned {
        let (feedback, mark, notes) = graded(&p, g, &b.scale);
        let grade = db::homework::submissions::Grade {
            feedback: Some(&feedback),
            mark: w.mark.as_deref().or(mark.as_deref()),
            task_notes: &notes,
            returned_at: Some(now - Duration::hours(2)),
        };
        db::homework::submissions::grade(tx, sub.id, &grade).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The demo's homework loads as "Wczytaj egzamin" would load it, every work's answers are in
    /// range, the returned grade gets a mark from the scale and the draft fits the tasks.
    #[test]
    fn test_the_demo_homework_loads_and_its_grades_fit() {
        let raw = include_str!("../../../../data/demo/polski-4a-liceum.json");
        let demo: DemoHomework = serde_json::from_str(raw).expect("demo json");
        let s = demo.homework.expect("homework");
        assert!(seat::normalize_pin(&s.pin).is_some());
        let item = &s.items[0];
        let b = build(item).expect("builds");
        assert!(
            b.variants[0].tasks.len() >= 4,
            "{:?}",
            b.variants[0].tasks.len()
        );
        assert!(
            b.scale.is_empty(),
            "a loaded exam has no scale, as in the app"
        );
        let (mut returned, mut drafts) = (0, 0);
        for w in &item.works {
            assert!(w.number <= s.seats);
            let p = prepare(&b, w).expect("answers in range");
            assert!(
                p.checked.iter().any(|c| c.right.is_some()),
                "a closed task is checked"
            );
            if let Some(g) = &w.returned {
                let (feedback, mark, notes) = graded(&p, g, &b.scale);
                assert!(!feedback.is_empty() && mark.is_none() && w.mark.is_some());
                assert!(notes["total"].as_u64().unwrap() <= u64::from(p.max));
                returned += 1;
            }
            if let Some(g) = &w.draft {
                assert!(
                    drafted(&p, g, &b.scale)["mark"].is_null(),
                    "no scale: no mark"
                );
                drafts += 1;
            }
            let extra = item.extra_minutes.unwrap_or(0);
            assert!(w.took_minutes <= i64::from(item.minutes.map_or(i16::MAX, |m| m + extra)));
        }
        assert_eq!((returned, drafts), (2, 1));
        assert!(item.adapt && !item.versions.is_empty());
        for v in &item.versions {
            version(&b, v).expect("a good version");
        }
    }
}
