//! Demo only: the showcase lesson-studio design (class profile, a source, an approved proposal
//! and its materials) written into the demo class. Re-running replaces the demo teacher's designs.
//! Phase 22 (E1): a design may be seeded ready ("Gotowa": every material approved, the final
//! documents marked built), and the extra classes (2HR) carry designs of their own.

use anyhow::{Context, Result, bail};
use domain::studio::{ClassProfile, DesignInput, Proposal, validate_material};
use serde::Deserialize;
use sqlx::PgConnection;
use uuid::Uuid;

/// Studio part of the demo content file.
#[derive(Deserialize, Default)]
pub struct DemoStudio {
    #[serde(default)]
    studio_profile: Option<ClassProfile>,
    #[serde(default)]
    studio: Vec<DemoDesign>,
}

#[derive(Deserialize)]
pub struct DemoDesign {
    /// Year-plan lesson this design prepares (global lesson number).
    lesson_seq: Option<i32>,
    #[serde(default)]
    sources: Vec<DemoSource>,
    input: DesignInput,
    #[serde(default)]
    proposal: Option<Proposal>,
    #[serde(default)]
    materials: Vec<DemoMaterial>,
    /// Phase 11 demo: a design still collecting anonymous student answers (CR-04, fictional).
    #[serde(default)]
    round: Option<crate::seed_round::DemoRound>,
    /// Phase 22 (E1): the pack is ready - every material approved and "Generuj dokumenty
    /// końcowe" done, so the plan shows "Gotowa" and the ZIP and the pupils' page download at
    /// once. The documents are built when the ZIP is downloaded (the demo file's test checks
    /// the materials against the pre-share checks).
    #[serde(default)]
    ready: bool,
    /// Phase 23 (S10): shared with the class ("Udostępnij uczniom") - pupils see it with the
    /// demo class's code. Only a ready design can be shared.
    #[serde(default)]
    shared: bool,
}

impl DemoStudio {
    /// The demo class's designs (for the demo file's test).
    #[cfg(test)]
    pub fn designs(&self) -> &[DemoDesign] {
        &self.studio
    }
}

impl DemoDesign {
    /// Phase 23 (S10): for a shared design, whether it is ready (only a ready one can be).
    #[cfg(test)]
    pub fn shared(&self) -> Option<bool> {
        self.shared.then_some(self.ready)
    }

    /// Topic, duration, proposal, the wzory and the materials as (kind, content) - for the demo
    /// file's test; `None` for a design still collecting the students' answers.
    #[cfg(test)]
    #[allow(clippy::type_complexity)]
    pub fn pack(
        &self,
    ) -> Option<(
        &str,
        u16,
        &Proposal,
        &domain::studio::styles::Styles,
        Vec<(String, serde_json::Value)>,
    )> {
        let p = self.proposal.as_ref()?;
        let materials = self
            .materials
            .iter()
            .map(|m| (m.kind.clone(), m.content.clone()))
            .collect();
        Some((
            &self.input.topic,
            self.input.duration,
            p,
            &self.input.settings.styles,
            materials,
        ))
    }
}

#[derive(Deserialize)]
struct DemoSource {
    title: String,
    content: String,
}

#[derive(Deserialize)]
struct DemoMaterial {
    kind: String,
    content: serde_json::Value,
}

/// Write the studio demo for the demo class (inside the seeding transaction).
pub async fn seed(
    tx: &mut PgConnection,
    school_id: Uuid,
    teacher_id: Uuid,
    class_id: Uuid,
    programme_id: Uuid,
    demo: &DemoStudio,
) -> Result<usize> {
    if let Some(p) = &demo.studio_profile {
        db::studio::profile::set(tx, class_id, p).await?;
    }
    for d in db::studio::designs::list(tx, teacher_id).await? {
        db::studio::designs::delete(tx, d.id).await?;
    }
    for s in db::studio::sources::list(tx, teacher_id).await? {
        db::studio::sources::delete(tx, teacher_id, s.id).await?;
    }
    let lessons = db::lessons::list(tx, programme_id).await?;
    for d in &demo.studio {
        design(tx, school_id, teacher_id, class_id, &lessons, d).await?;
    }
    Ok(demo.studio.len())
}

/// One demo design of a class, on the plan lesson `lesson_seq` of `lessons` (Phase 22: the
/// extra classes' designs too, after `seed` has removed the teacher's old ones).
pub async fn design(
    tx: &mut PgConnection,
    school_id: Uuid,
    teacher_id: Uuid,
    class_id: Uuid,
    lessons: &[db::lessons::Lesson],
    d: &DemoDesign,
) -> Result<Uuid> {
    let mut input = d.input.clone();
    domain::studio::taxonomy::normalize(&mut input);
    input.class_id = Some(class_id);
    input.lesson_id = d
        .lesson_seq
        .and_then(|seq| lessons.iter().find(|l| l.seq == seq))
        .map(|l| l.id);
    input.source_ids.clear();
    for s in &d.sources {
        let new = db::studio::sources::NewSource {
            kind: "text",
            title: &s.title,
            url: None,
            file_name: None,
            content: &s.content,
        };
        input.source_ids.push(
            db::studio::sources::create(tx, school_id, teacher_id, &new)
                .await?
                .id,
        );
    }
    let id = db::studio::designs::create(tx, school_id, teacher_id, &input).await?;
    if let Some(r) = &d.round {
        crate::seed_round::seed(tx, school_id, id, r).await?;
        return Ok(id);
    }
    let proposal = d
        .proposal
        .as_ref()
        .context("demo design without round needs a proposal")?;
    db::studio::designs::set_proposal(tx, id, proposal, false).await?;
    for m in &d.materials {
        if let Err(e) = validate_material(&m.kind, &m.content) {
            bail!("demo material {}: {e}", m.kind);
        }
        db::studio::materials::put_generated(tx, school_id, id, &m.kind, &m.content, true)
            .await
            .context("material")?;
    }
    db::studio::designs::set_status(tx, id, "materials_ready").await?;
    if d.ready {
        for m in &d.materials {
            db::studio::materials::set_approved(tx, id, &m.kind, true).await?;
        }
        db::studio::designs::set_final(tx, id).await?;
    }
    if d.shared {
        // What "Udostępnij uczniom" would share now (`api::pupil_view`).
        let design = db::studio::designs::get(tx, id)
            .await?
            .context("demo design")?;
        let materials = db::studio::materials::list(tx, id).await?;
        let pack = api::pupil_view(&design, materials)
            .context("a shared demo design must be ready and have pupils' materials")?;
        db::pupils::share(tx, school_id, class_id, id, &input.topic, &pack).await?;
    }
    Ok(id)
}
