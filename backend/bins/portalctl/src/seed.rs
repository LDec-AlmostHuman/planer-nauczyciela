//! `seed-demo`: loads the showcase class (demo for teachers, not for real use) from a JSON file:
//! school + licence from the activation code, a teacher, the class with a fictional roster, the
//! year outline, lessons in the real slots and unit materials. Re-running replaces the demo class.

use anyhow::{Context, Result, ensure};
use api::generation::context::class_context;
use domain::generation::{LessonDraft, Outline, assign_ranges};
use domain::materials::UnitMaterials;
use domain::plan::{LostSlot, available_slots};
use domain::{ClassInput, Role};
use licence::{KeyRing, decode_and_verify};
use serde::Deserialize;
use serde_json::json;

/// Demo content file.
#[derive(Deserialize)]
pub struct DemoContent {
    teacher_name: String,
    class: ClassInput,
    roster: Vec<String>,
    prompt: String,
    outline: Outline,
    lessons: Vec<LessonDraft>,
    materials: Vec<DemoMaterials>,
    /// Reserve target (Phase 10).
    #[serde(default)]
    reserve: i32,
    /// Slots where the lesson did not take place (Phase 10).
    #[serde(default)]
    lost_slots: Vec<LostSlot>,
    /// Lesson statuses by lesson number (Phase 10).
    #[serde(default)]
    statuses: Vec<DemoStatus>,
    /// Phase 23 (S10): the demo class's code for the pupils' pages (e.g. "PLAN-ER4A").
    #[serde(default)]
    pupil_code: Option<String>,
    #[serde(flatten)]
    studio: crate::seed_studio::DemoStudio,
    #[serde(flatten)]
    school: crate::seed_school::DemoSchool,
    #[serde(flatten)]
    podstawa: crate::seed_podstawa::DemoPodstawa,
    #[serde(flatten)]
    extra: crate::seed_extra::DemoExtra,
    /// Phase 23 Stage 2 (H7): register numbers, a given sprawdzian and pupils' works.
    #[serde(flatten)]
    homework: crate::seed_homework::DemoHomework,
    /// Phase 23 Stage 3 (A6): pupils' needs, versions, activity and a report.
    #[serde(flatten)]
    adaptation: crate::seed_adaptation::DemoAdaptation,
}

#[derive(Deserialize)]
struct DemoStatus {
    seq: i32,
    status: String,
    #[serde(default)]
    note: Option<String>,
}

#[derive(Deserialize)]
struct DemoMaterials {
    unit_index: i32,
    content: UnitMaterials,
}

/// Load the demo into the database (owner connection).
pub async fn seed(
    pool: &db::Db,
    code: &str,
    email: &str,
    password: &str,
    content: &str,
) -> Result<()> {
    let ring = KeyRing::parse(&std::env::var("PORTAL_LICENCE_PUBKEYS").unwrap_or_default())?;
    let lic = decode_and_verify(code, &ring)?;
    let demo: DemoContent = serde_json::from_str(content).context("demo content JSON")?;
    let schedule = calendar::compute(&demo.class.calendar)?;
    // Phase 10: lessons are laid on the available slots (calendar minus lost slots); the rest is
    // the reserve.
    let slots = available_slots(&schedule, &demo.lost_slots);
    let reserve = usize::try_from(demo.reserve).unwrap_or(0);
    ensure!(
        schedule.total_slots as usize == demo.lessons.len() + reserve,
        "lessons {} + reserve {reserve} != slots {}",
        demo.lessons.len(),
        schedule.total_slots
    );
    ensure!(
        slots.len() >= demo.lessons.len(),
        "lost slots use more than the reserve"
    );
    let mut units = demo.outline.units.clone();
    ensure!(
        units.iter().map(|u| u.lessons).sum::<u32>() as usize == demo.lessons.len(),
        "outline sum != lessons"
    );

    let mut tx = db::system_tx(pool).await?;
    db::schools::ensure(&mut tx, lic.school_id, &lic.school_name).await?;
    let compact: String = code.split_whitespace().collect();
    db::licences::install(&mut tx, &lic, &compact, None).await?;
    let hash = api::auth::password::hash(password).context("hash")?;
    let teacher = match db::users::find_for_login(&mut tx, email).await? {
        Some((u, _)) => {
            db::users::set_password(&mut tx, u.id, &hash).await?;
            u
        }
        None => {
            let new = db::users::NewUser {
                school_id: Some(lic.school_id),
                email,
                full_name: &demo.teacher_name,
                role: Role::Teacher,
                password_hash: &hash,
                must_change_password: false,
            };
            let u = db::users::create(&mut tx, &new).await?;
            db::users::set_password(&mut tx, u.id, &hash).await?;
            u
        }
    };
    for old in db::classes::ids_by_name(&mut tx, teacher.id, &demo.class.name).await? {
        db::classes::delete(&mut tx, old).await?;
    }
    let class_id = db::classes::create(&mut tx, lic.school_id, teacher.id, &demo.class).await?;
    db::classes::set_demo_roster(&mut tx, class_id, &demo.roster).await?;
    if let Some(typed) = &demo.pupil_code {
        let code = domain::studio::pupil::normalize_code(typed).context("demo pupil_code")?;
        let made = db::pupils::put_code(&mut tx, lic.school_id, class_id, &code).await?;
        ensure!(made, "demo pupil_code {typed} is taken by another class");
    }
    crate::seed_school::seed(&mut tx, lic.school_id, class_id, &demo.roster, &demo.school).await?;
    let class = db::classes::get(&mut tx, class_id)
        .await?
        .context("class")?;
    let mut ctx = class_context(&class, &schedule);
    ctx.slot_periods = slots
        .iter()
        .take(demo.lessons.len())
        .map(|x| x.period)
        .collect();
    assign_ranges(&mut units, &ctx);
    let outline = Outline {
        summary: demo.outline.summary.clone(),
        units: units.clone(),
    };
    let start = db::programmes::Start {
        prompt: &demo.prompt,
        reserve: demo.reserve,
        semester: "year",
        brief: &Default::default(),
        hours: None,
    };
    let pid = db::programmes::reset(&mut tx, lic.school_id, class_id, &start).await?;
    db::programmes::set_outline(&mut tx, pid, &outline, "lessons_ready").await?;
    db::programmes::set_lost_slots(&mut tx, pid, &demo.lost_slots).await?;
    for (i, l) in demo.lessons.iter().enumerate() {
        let slot = slots[i];
        let seq = i as u32 + 1;
        let unit = units
            .iter()
            .find(|u| (u.from_seq..=u.to_seq).contains(&seq))
            .context("unit")?;
        let data = db::lessons::LessonData {
            topic: &l.topic,
            objectives: &l.objectives,
            activities: &l.activities,
            homework: l.homework.as_deref(),
            reading: l.reading.as_deref(),
            requirements: &l.requirements,
            culture_refs: &l.culture_refs,
        };
        let (s, p, u) = (seq as i32, slot.period as i32, unit.index as i32);
        // Phase 22 (C3): a demo lesson may continue the topic before (`continues`).
        let c = l.continues;
        db::lessons::put_generated(&mut tx, lic.school_id, pid, s, p, slot.date, u, c, &data)
            .await?;
    }
    for l in db::lessons::list(&mut tx, pid).await? {
        if let Some(st) = demo.statuses.iter().find(|x| x.seq == l.seq) {
            db::lesson_plan::set_status(&mut tx, l.id, &st.status, st.note.as_deref()).await?;
        }
    }
    for m in &demo.materials {
        db::materials::put_generated(&mut tx, lic.school_id, pid, m.unit_index, &m.content).await?;
    }
    let follows = (
        class_id,
        demo.class.subject.as_str(),
        demo.class.school_type.as_str(),
    );
    crate::seed_podstawa::seed(&mut tx, lic.school_id, follows, pid, &demo.podstawa).await?;
    let designs = crate::seed_studio::seed(
        &mut tx,
        lic.school_id,
        teacher.id,
        class_id,
        pid,
        &demo.studio,
    )
    .await?;
    let extra = crate::seed_extra::seed(&mut tx, lic.school_id, teacher.id, &demo.extra).await?;
    crate::seed_homework::seats(&mut tx, lic.school_id, class_id, &demo.homework).await?;
    let profiles =
        crate::seed_adaptation::seed(&mut tx, lic.school_id, class_id, &demo.adaptation).await?;
    let works =
        crate::seed_homework::seed(&mut tx, lic.school_id, class_id, teacher.id, &demo.homework)
            .await?;
    let detail = json!({ "class_id": class_id, "demo": true, "studio_designs": designs, "extra_classes": extra, "homework_works": works, "pupil_profiles": profiles });
    db::audit::record(
        &mut tx,
        Some(lic.school_id),
        Some(teacher.id),
        "demo_seeded",
        detail,
    )
    .await?;
    tx.commit().await?;
    println!(
        "demo seeded: school {} ({}), class {} with {} lessons",
        lic.school_name,
        lic.school_id,
        class_id,
        demo.lessons.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::DemoContent;
    use domain::studio::validate_material;

    /// Phase 22 (E1): every lesson of the demo file (the 4A class's and the extra classes') is
    /// valid and passes the pre-share checks with no error or warning - the demo shows a clean
    /// pack, and a "Gotowa" pack really builds.
    #[test]
    fn test_demo_lessons_are_valid_and_pass_the_checks() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../data/demo/polski-4a-liceum.json"
        );
        let text = std::fs::read_to_string(path).expect("demo file");
        let demo: DemoContent = serde_json::from_str(&text).expect("demo file shape");
        let designs: Vec<_> = demo
            .studio
            .designs()
            .iter()
            .chain(demo.extra.designs())
            .filter_map(|d| d.pack())
            .collect();
        assert!(designs.len() >= 2, "4A and 2HR lessons");
        for (topic, duration, proposal, styles, materials) in designs {
            for (kind, content) in &materials {
                validate_material(kind, content).unwrap_or_else(|e| panic!("{topic}, {kind}: {e}"));
            }
            // A proposal's own warning (e.g. "does the class know the Iliad?") is content the
            // teacher should see in "Sprawdź przed udostępnieniem"; nothing else may be found.
            let checks = domain::studio::checks::run(duration, proposal, &materials, 0, styles);
            let found: Vec<_> = checks.iter().filter(|c| c.code != "source_gap").collect();
            assert!(found.is_empty(), "{topic}: {found:?}");
        }
    }

    /// Phase 23 (S10): the demo class's code is a valid class code as shown, and the lessons it
    /// shares are ready - the seed shares what "Udostępnij uczniom" would.
    #[test]
    fn test_the_demo_class_shares_ready_lessons_with_a_valid_code() {
        use domain::studio::pupil::{display_code, normalize_code};
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../data/demo/polski-4a-liceum.json"
        );
        let text = std::fs::read_to_string(path).expect("demo file");
        let demo: DemoContent = serde_json::from_str(&text).expect("demo file shape");
        let code = demo.pupil_code.as_deref().expect("pupil_code");
        assert_eq!(
            normalize_code(code).map(|c| display_code(&c)).as_deref(),
            Some(code)
        );
        let shared: Vec<bool> = demo
            .studio
            .designs()
            .iter()
            .filter_map(|d| d.shared())
            .collect();
        assert!(
            !shared.is_empty() && shared.iter().all(|ready| *ready),
            "{shared:?}"
        );
    }
}
