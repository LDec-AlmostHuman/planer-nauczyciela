//! Phase 09 studio jobs: regenerate one item of a material (refused when it or the material is
//! locked) and the AI review of the whole pack.

use super::chat::ask;
use super::client::GatewayError;
use super::pii::scrub;
use super::stages::Failure;
use super::studio::{JobCtx, resolves};
use crate::state::AppState;
use db::studio::jobs::StudioJob;
use domain::generation::Usage;
use domain::studio::items::{insert_after, move_refs, moved, prune_refs};
use domain::studio::{
    ItemResult, ItemTask, RelatedMaterial, ReviewResult, ReviewTask, validate_item,
    validate_material,
};
use serde_json::{Value, json};

/// Regenerate the item at `instruction.path` of material `job.kind`.
pub async fn item(state: &AppState, job: &StudioJob, c: JobCtx) -> Result<Usage, Failure> {
    let kind = job.kind.clone().ok_or(Failure::Missing)?;
    let path = c
        .instruction
        .get("path")
        .and_then(Value::as_str)
        .ok_or(Failure::Missing)?
        .to_string();
    let note = scrub(
        c.instruction
            .get("note")
            .and_then(Value::as_str)
            .unwrap_or_default(),
    );
    let proposal = c.design.proposal.clone().ok_or(Failure::Missing)?;
    let mut tx = db::system_tx(&state.db).await?;
    let all = db::studio::materials::list(&mut tx, c.design.id).await?;
    tx.commit().await?;
    let m = all
        .iter()
        .find(|m| m.kind == kind)
        .ok_or(Failure::Missing)?;
    if m.locked || m.locked_items.contains(&path) {
        return Err(Failure::Locked);
    }
    // Phase 27 (the pilot teacher's test 3: "poprosiłem o … podział slajdów"): one slide becomes two.
    let split = kind == "presentation"
        && c.instruction
            .get("split")
            .and_then(Value::as_bool)
            .unwrap_or_else(|| domain::studio::asks::split(&note));
    let task = ItemTask {
        context: c.context,
        input: c.input,
        proposal,
        sources: c.sources,
        kind: kind.clone(),
        material: m.content.clone(),
        path: path.clone(),
        instruction: note,
        split,
    };
    let r: ItemResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/studio-item",
        &task,
    )
    .await?;
    let mut content = validate_item(&kind, &m.content, &path, &r.item)
        .map_err(|_| Failure::Gateway(GatewayError::Failed))?;
    if let Some(second) = &r.second {
        content = insert_after(&content, &path, second).ok_or(Failure::Missing)?;
        // A slide may point at a later slide of its own deck too.
        move_refs(&mut content, &kind, &path);
        validate_material(&kind, &content).map_err(|_| Failure::Gateway(GatewayError::Failed))?;
    }
    let pairs: Vec<(String, Value)> = all
        .iter()
        .map(|x| {
            (
                x.kind.clone(),
                if x.kind == kind {
                    content.clone()
                } else {
                    x.content.clone()
                },
            )
        })
        .collect();
    prune_refs(&mut content, &|x| resolves(&pairs, x));
    let mut tx = db::system_tx(&state.db).await?;
    db::studio::materials::replace(&mut tx, c.design.id, &kind, &content, false).await?;
    if r.second.is_some() {
        after_split(&mut tx, &c.design, &all, &kind, &path).await?;
    }
    tx.commit().await?;
    Ok(r.usage)
}

/// Phase 27: the slides behind the new one moved on by one - so do the links to them in the other
/// materials, the teacher's locks and the open impacts.
async fn after_split(
    conn: &mut db::PgConnection,
    design: &db::studio::designs::Design,
    all: &[db::studio::materials::Material],
    kind: &str,
    path: &str,
) -> Result<(), Failure> {
    for m in all {
        if m.kind == kind {
            let locks: Vec<String> = m.locked_items.iter().map(|p| moved(p, path)).collect();
            if locks != m.locked_items {
                db::studio::materials::set_locked_items(conn, design.id, kind, &locks).await?;
            }
            continue;
        }
        let mut content = m.content.clone();
        if move_refs(&mut content, kind, path) {
            db::studio::materials::set_links(conn, design.id, &m.kind, &content).await?;
        }
    }
    let mut impacts = design.impacts.clone();
    for i in &mut impacts {
        for r in [&mut i.source, &mut i.target] {
            if r.kind == kind {
                r.path = moved(&r.path, path);
            }
        }
    }
    if impacts != design.impacts {
        db::studio::designs::set_impacts(conn, design.id, &impacts).await?;
    }
    Ok(())
}

/// Review the whole pack and store the issues on the design.
pub async fn review(state: &AppState, c: JobCtx) -> Result<Usage, Failure> {
    let proposal = c.design.proposal.clone().ok_or(Failure::Missing)?;
    let mut tx = db::system_tx(&state.db).await?;
    let materials = db::studio::materials::list(&mut tx, c.design.id).await?;
    tx.commit().await?;
    let materials = materials
        .into_iter()
        .map(|m| RelatedMaterial {
            kind: m.kind,
            content: m.content,
        })
        .collect();
    let task = ReviewTask {
        context: c.context,
        input: c.input,
        proposal,
        materials,
    };
    let r: ReviewResult = ask(
        state,
        &c.code,
        &c.chat,
        &c.job_id,
        "/v1/tasks/studio-review",
        &task,
    )
    .await?;
    let review = json!({ "created_at": chrono::Utc::now(), "issues": r.issues });
    let mut tx = db::system_tx(&state.db).await?;
    db::studio::designs::set_review(&mut tx, c.design.id, &review).await?;
    tx.commit().await?;
    Ok(r.usage)
}
