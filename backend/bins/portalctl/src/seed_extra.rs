//! Phase 17 demo: more classes of the demo teacher, planned from a teacher's own rozkład - the
//! vocational class 2HR uses the pilot teacher's real "Zarządzanie kampanią reklamową" list (90 lessons, read
//! from his scan by our parser; shown with his consent). The plan is created exactly as the import
//! does it (`api::rozklad::create_plan`); the first lessons are filled in as the AI fill would,
//! the rest keep only their topics - so the demo shows both states. The filled lessons carry
//! requirement codes of the official technik reklamy podstawa (PGF.08), loaded separately with
//! `portalctl import-podstawa`. Phase 22 (E1): a class may carry lesson-studio designs on its
//! plan lessons (2HR: a marketing lesson with a fictional company's data).

use anyhow::{Context, Result, anyhow, ensure};
use domain::ClassInput;
use domain::plan::{LessonRequirement, valid_requirements};
use domain::studio::ClassProfile;
use serde::Deserialize;
use uuid::Uuid;

/// Extra classes in the demo content file.
#[derive(Deserialize, Default)]
pub struct DemoExtra {
    #[serde(default)]
    extra_classes: Vec<ExtraClass>,
}

#[derive(Deserialize)]
struct ExtraClass {
    class: ClassInput,
    #[serde(default)]
    studio_profile: Option<ClassProfile>,
    /// Name of the teacher's rozkład file.
    source: String,
    /// Topics in lesson order.
    topics: Vec<api::rozklad::TopicIn>,
    /// Lessons already filled in (the rest keep only their topics).
    #[serde(default)]
    lessons: Vec<FilledLesson>,
    /// Phase 22 (E1): lesson-studio designs on this class's plan lessons.
    #[serde(default)]
    studio: Vec<crate::seed_studio::DemoDesign>,
}

impl DemoExtra {
    /// Every extra class's designs (for the demo file's test).
    #[cfg(test)]
    pub fn designs(&self) -> impl Iterator<Item = &crate::seed_studio::DemoDesign> {
        self.extra_classes.iter().flat_map(|x| &x.studio)
    }
}

#[derive(Deserialize)]
struct FilledLesson {
    seq: i32,
    objectives: Vec<String>,
    activities: String,
    #[serde(default)]
    culture_refs: Vec<String>,
    /// Requirements from the class's official podstawa (2026-11-10: 2HR - PGF.08 codes).
    #[serde(default)]
    requirements: Vec<LessonRequirement>,
}

/// Create the extra classes for the demo teacher; returns their ids.
pub async fn seed(
    tx: &mut db::Tx,
    school_id: Uuid,
    teacher_id: Uuid,
    extra: &DemoExtra,
) -> Result<Vec<Uuid>> {
    let mut ids = Vec::new();
    for x in &extra.extra_classes {
        for old in db::classes::ids_by_name(tx, teacher_id, &x.class.name).await? {
            db::classes::delete(tx, old).await?;
        }
        let class_id = db::classes::create(tx, school_id, teacher_id, &x.class).await?;
        if let Some(p) = &x.studio_profile {
            db::studio::profile::set(tx, class_id, p).await?;
        }
        let class = db::classes::get(tx, class_id)
            .await?
            .context("extra class")?;
        let topics = api::rozklad::topics(&x.topics);
        let pid = api::rozklad::create_plan(tx, school_id, &class, &topics, &x.source)
            .await
            .map_err(|e| anyhow!("plan of {}: {e:?}", x.class.name))?;
        let lessons = db::lessons::list(tx, pid).await?;
        for f in &x.lessons {
            let l = lessons
                .iter()
                .find(|l| l.seq == f.seq)
                .context("filled lesson seq")?;
            ensure!(
                valid_requirements(&f.requirements),
                "requirements of lesson {}",
                f.seq
            );
            let data = db::lessons::LessonData {
                topic: &l.topic,
                objectives: &f.objectives,
                activities: &f.activities,
                homework: None,
                reading: None,
                requirements: &f.requirements,
                culture_refs: &f.culture_refs,
            };
            db::lessons::put_generated(
                tx,
                school_id,
                pid,
                l.seq,
                l.period_index,
                l.date,
                l.unit_index,
                l.cont,
                &data,
            )
            .await?;
        }
        for d in &x.studio {
            crate::seed_studio::design(tx, school_id, teacher_id, class_id, &lessons, d).await?;
        }
        ids.push(class_id);
    }
    Ok(ids)
}
