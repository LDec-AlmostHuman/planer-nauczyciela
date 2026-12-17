//! Phase 23 Stage 3 (A6): the demo class's fictional pupils who learn in their own way - what helps
//! a register number, a finished and approved version of the shared lesson, what the pupil did in it
//! and the summary "Jak się uczy" - so that Stage 3 can be shown without a class and without waiting
//! for a model. Everything passes the checks the app makes on a model's answer. The versions of the
//! demo's homework are in `seed_homework.rs`.

use anyhow::{Context, Result, bail, ensure};
use chrono::{Days, Utc};
use db::PgConnection;
use db::adapt::versions::{Of, all, approve, enqueue, of_seat, save_study};
use db::adapt::{activity, profiles, reports, version_queue};
use domain::adapt::profile::NEEDS;
use domain::adapt::version::{check_version, kinds, of_kind, study_set};
use domain::studio::validate_material;
use serde::Deserialize;
use serde_json::{Map, Value, json};
use uuid::Uuid;

/// The demo JSON's `adaptation` (none: no pupil has a profile).
#[derive(Deserialize, Default)]
pub struct DemoAdaptation {
    #[serde(default)]
    adaptation: Option<Seed>,
}

#[derive(Deserialize)]
struct Seed {
    profiles: Vec<Needs>,
    #[serde(default)]
    lesson_versions: Vec<LessonVersion>,
    #[serde(default)]
    activity: Vec<Activity>,
    #[serde(default)]
    checks: Vec<Check>,
    #[serde(default)]
    reports: Vec<Report>,
}

#[derive(Deserialize)]
struct Needs {
    number: i16,
    needs: Vec<String>,
    #[serde(default)]
    note: String,
}

/// A pupil's version of the class's shared lesson.
#[derive(Deserialize)]
struct LessonVersion {
    number: i16,
    approved: bool,
    /// `{note, examples, worksheet, exit_ticket}`.
    materials: Map<String, Value>,
}

#[derive(Deserialize)]
struct Activity {
    number: i16,
    days_ago: u64,
    part: String,
    opens: u32,
    seconds: i32,
}

/// "Sprawdź, co potrafisz": right on the last of the tries.
#[derive(Deserialize)]
struct Check {
    number: i16,
    tries: u8,
    ticked: i16,
    items: i16,
}

#[derive(Deserialize)]
struct Report {
    number: i16,
    summary: String,
    suggestions: Vec<Suggestion>,
}

#[derive(Deserialize)]
struct Suggestion {
    need: String,
    change: String,
    reason: String,
}

/// The version's materials in the study set's order, each checked like a model's answer.
fn version(study: &Value, own: &Map<String, Value>) -> Result<Value> {
    let mut made = Vec::new();
    for kind in kinds(study) {
        let content = own
            .get(&kind)
            .with_context(|| format!("demo version: no {kind}"))?;
        let source = of_kind(study, &kind).context("study")?;
        if let Err(e) =
            validate_material(&kind, content).and_then(|()| check_version(&kind, source, content))
        {
            bail!("demo version {kind}: {e}");
        }
        made.push(json!({ "kind": kind, "content": content }));
    }
    Ok(Value::Array(made))
}

/// Keep a finished version, as the worker would, and approve it.
pub async fn keep_version(
    tx: &mut PgConnection,
    school_id: Uuid,
    of: Of,
    p: &profiles::Profile,
    materials: &Value,
    approved: bool,
) -> Result<()> {
    enqueue(tx, school_id, of, p).await?;
    let v = of_seat(tx, of, p.seat_id).await?.context("demo version")?;
    version_queue::park(tx, v.id).await?;
    version_queue::made(tx, v.id, materials, true, (0, 0)).await?;
    if approved {
        approve(tx, of, Some(&[p.number]), true).await?;
    }
    Ok(())
}

/// Seed what Stage 3 keeps of the class's numbers (they are there already); returns how many have
/// a profile.
pub async fn seed(
    tx: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    demo: &DemoAdaptation,
) -> Result<usize> {
    let Some(s) = &demo.adaptation else {
        return Ok(0);
    };
    for p in &s.profiles {
        let known = p.needs.iter().all(|n| NEEDS.iter().any(|k| k.code == n));
        ensure!(known, "demo profile {}: unknown need", p.number);
        let kept = profiles::set_needs(tx, class_id, p.number, &p.needs, &p.note).await?;
        ensure!(kept, "demo profile: no number {}", p.number);
    }
    let all_profiles = profiles::of_class(tx, class_id).await?;
    let pupil = |n: i16| {
        all_profiles
            .iter()
            .find(|p| p.number == n)
            .with_context(|| format!("demo adaptation: no number {n}"))
    };
    // The class's shared lesson, with its study set as "Udostępnij uczniom" keeps it.
    let lesson: Uuid = db::pupils::of_class(tx, class_id)
        .await?
        .first()
        .map(|l| l.design_id)
        .context("demo adaptation: the class shares no lesson")?;
    let materials = db::studio::materials::list(tx, lesson).await?;
    let study = study_set(materials.iter().map(|m| (m.kind.as_str(), &m.content)))
        .context("demo adaptation: the lesson has no study set")?;
    save_study(tx, school_id, lesson, &study).await?;
    for v in &s.lesson_versions {
        let made = version(&study, &v.materials)?;
        keep_version(
            tx,
            school_id,
            Of::Lesson(lesson),
            pupil(v.number)?,
            &made,
            v.approved,
        )
        .await?;
    }
    ensure!(all(tx, Of::Lesson(lesson)).await?.len() == s.lesson_versions.len());
    let today = Utc::now().date_naive();
    for a in &s.activity {
        let (seat, day) = (pupil(a.number)?.seat_id, today - Days::new(a.days_ago));
        for i in 0..a.opens {
            let seconds = if i == 0 { a.seconds } else { 0 };
            activity::add(tx, seat, lesson, &a.part, day, true, seconds).await?;
        }
    }
    for c in &s.checks {
        let seat = pupil(c.number)?.seat_id;
        for i in 1..=c.tries {
            activity::answered(tx, seat, lesson, i == c.tries).await?;
        }
        activity::ticked(tx, seat, lesson, c.ticked, c.items).await?;
    }
    for r in &s.reports {
        let open: Vec<reports::Suggested> = r
            .suggestions
            .iter()
            .map(|x| reports::Suggested {
                need: x.need.clone(),
                change: x.change.clone(),
                reason: x.reason.clone(),
                state: "open".into(),
            })
            .collect();
        reports::save(tx, pupil(r.number)?.seat_id, &r.summary, &open).await?;
    }
    Ok(s.profiles.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The demo's version is one the app would take from a model, and its suggestions name needs
    /// the pupil does not have yet.
    #[test]
    fn test_the_demo_version_passes_the_apps_checks() {
        let raw = include_str!("../../../../data/demo/polski-4a-liceum.json");
        let demo: DemoAdaptation = serde_json::from_str(raw).expect("demo json");
        let s = demo.adaptation.expect("adaptation");
        let all: Value = serde_json::from_str(raw).expect("json");
        let materials = all["studio"][0]["materials"].as_array().expect("materials");
        let study = study_set(
            materials
                .iter()
                .map(|m| (m["kind"].as_str().unwrap_or_default(), &m["content"])),
        )
        .expect("study set");
        assert!(!s.lesson_versions.is_empty());
        for v in &s.lesson_versions {
            let made = version(&study, &v.materials).expect("a good version");
            assert_eq!(kinds(&made), kinds(&study));
        }
        for r in &s.reports {
            let p = s.profiles.iter().find(|p| p.number == r.number);
            let has = |n: &String| p.is_some_and(|p| p.needs.contains(n));
            assert!(
                r.suggestions
                    .iter()
                    .all(|x| (x.change == "add") != has(&x.need))
            );
        }
    }
}
