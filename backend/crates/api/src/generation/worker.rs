//! Background worker: claims queued generation jobs and runs them through the gateway.

use super::client::GatewayError;
use super::stages::{Failure, execute};
use super::studio;
use crate::state::AppState;
use std::time::Duration;

/// Attempts while the gateway or its model is unavailable. 2026-11-10 (kit rehearsal): on a first
/// start the model downloads and loads for minutes - jobs wait (30 s apart, about an hour) instead
/// of failing at once.
pub(super) const MAX_ATTEMPTS: i32 = 120;
/// Pause after a job went back to the queue because the gateway was unavailable.
const WAIT: Duration = Duration::from_secs(30);

/// Put a job back to wait for the provider (`GatewayError::pause`).
pub(super) async fn pause(
    conn: &mut db::PgConnection,
    queue: db::ai::Queue,
    id: uuid::Uuid,
    g: GatewayError,
) -> Result<(), db::DbError> {
    let Some((wait, reason)) = g.pause() else {
        return Ok(());
    };
    let until = chrono::Utc::now() + chrono::Duration::from_std(wait).unwrap_or_default();
    tracing::info!(job = %id, reason, secs = wait.as_secs(), "job waits for the AI provider");
    db::ai::pause(conn, queue, id, until, reason).await
}

/// What one worker step did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// A job ran (finished or failed).
    Worked,
    /// A job went back to the queue: the gateway or model is not available yet.
    Waiting,
    /// Every queue is empty.
    Idle,
}

/// Run forever (spawned by the portal binary).
pub async fn run(state: AppState) {
    if let Ok(mut tx) = db::system_tx(&state.db).await {
        if let Ok(n) = db::jobs::recover(&mut tx).await
            && n > 0
        {
            tracing::info!(n, "requeued interrupted generation jobs");
        }
        if let Ok(n) = db::studio::jobs::recover(&mut tx).await
            && n > 0
        {
            tracing::info!(n, "requeued interrupted studio jobs");
        }
        if let Ok(n) = db::adapt::version_queue::recover(&mut tx).await
            && n > 0
        {
            tracing::info!(n, "requeued interrupted pupils' versions");
        }
        let _ = tx.commit().await;
    }
    let mut last_cleanup = std::time::Instant::now() - Duration::from_secs(3600);
    loop {
        // Phase 11 (CR-04): raw student answers are deleted 30 days after their round closed.
        if last_cleanup.elapsed() >= Duration::from_secs(3600) {
            last_cleanup = std::time::Instant::now();
            if let Ok(mut tx) = db::system_tx(&state.db).await
                && let Ok(n) = db::studio::rounds::cleanup(&mut tx).await
                && tx.commit().await.is_ok()
                && n > 0
            {
                tracing::info!(n, "deleted old student answers");
            }
            // Phase 12 (CR-01): rosters go 60 days after the end of their class's school year.
            if let Ok(mut tx) = db::system_tx(&state.db).await
                && let Ok(n) = db::roster::cleanup(&mut tx, (state.today)()).await
                && tx.commit().await.is_ok()
                && n > 0
            {
                tracing::info!(n, "deleted rosters of finished school years");
            }
            // Phase 23 Stage 2: pupils' sessions last a day.
            if let Ok(mut tx) = db::system_tx(&state.db).await
                && let Ok(n) = db::homework::sessions::cleanup(&mut tx, chrono::Utc::now()).await
                && tx.commit().await.is_ok()
                && n > 0
            {
                tracing::info!(n, "deleted expired pupil sessions");
            }
        }
        match step(&state).await {
            Ok(Step::Worked) => continue,
            Ok(Step::Waiting) => tokio::time::sleep(WAIT).await,
            Ok(Step::Idle) => tokio::time::sleep(Duration::from_secs(1)).await,
            Err(e) => {
                tracing::error!(error = ?e, "worker error");
                tokio::time::sleep(Duration::from_secs(5)).await;
            }
        }
    }
}

/// Claim and run one job (year-plan generation first, then the lesson studio, then the pupils'
/// versions). Returns `false` when every queue is empty.
pub async fn process_one(state: &AppState) -> Result<bool, db::DbError> {
    Ok(step(state).await? != Step::Idle)
}

/// One worker step: a year-plan job first, then a lesson-studio job, then (Phase 23 Stage 3) one
/// material of a pupil's version.
pub async fn step(state: &AppState) -> Result<Step, db::DbError> {
    match process_generation(state).await? {
        Step::Idle => {}
        s => return Ok(s),
    }
    match process_studio(state).await? {
        Step::Idle => super::version::process(state).await,
        s => Ok(s),
    }
}

async fn process_generation(state: &AppState) -> Result<Step, db::DbError> {
    let mut tx = db::system_tx(&state.db).await?;
    let Some(job) = db::jobs::claim(&mut tx).await? else {
        tx.commit().await?;
        return Ok(Step::Idle);
    };
    tx.commit().await?;
    let outcome = execute(state, &job).await;
    let mut tx = db::system_tx(&state.db).await?;
    let mut step = Step::Worked;
    match outcome {
        Ok(usage) => {
            db::jobs::finish(
                &mut tx,
                job.id,
                None,
                (usage.input_tokens, usage.output_tokens),
            )
            .await?;
            if job.stage == "lessons"
                && db::jobs::stage_done(&mut tx, job.programme_id, "lessons").await?
            {
                db::programmes::set_status(&mut tx, job.programme_id, "lessons_ready").await?;
                // 2026-12-11: the class's studio designs find their lessons in the new plan.
                if let Some(p) = db::programmes::get(&mut tx, job.programme_id).await? {
                    db::studio::relink::relink(&mut tx, p.class_id, p.id).await?;
                }
            }
        }
        Err(Failure::Gateway(GatewayError::Unavailable)) if job.attempts < MAX_ATTEMPTS => {
            db::jobs::requeue(&mut tx, job.id).await?;
            step = Step::Waiting;
        }
        // Phase 21: the own key's limit or credit - the job waits and resumes by itself.
        Err(Failure::Gateway(g)) if g.pause().is_some() => {
            pause(&mut tx, db::ai::Queue::Plan, job.id, g).await?;
        }
        // Phase 22 (B5): the teacher's own chat, as for the studio's jobs below.
        Err(Failure::Paste(p)) => {
            db::plan_chat::park(&mut tx, job.id, &p.path, &p.task).await?;
        }
        Err(Failure::PasteInvalid(reason)) => {
            tracing::info!(job = %job.id, "pasted plan answer refused");
            db::plan_chat::refuse(&mut tx, job.id, &reason).await?;
        }
        Err(f) => {
            tracing::warn!(job = %job.id, error = f.code(), "generation job failed");
            db::jobs::finish(&mut tx, job.id, Some(f.code()), (0, 0)).await?;
            // Phase 25 B6: the offer "Przypisz wymagania z nowej podstawy" comes back, so the
            // teacher can try again (the jobs queue only the działy still without them).
            if job.stage == "requirements" {
                db::programmes::set_requirements_dropped(&mut tx, job.programme_id, true).await?;
            }
        }
    }
    tx.commit().await?;
    Ok(step)
}

async fn process_studio(state: &AppState) -> Result<Step, db::DbError> {
    let mut tx = db::system_tx(&state.db).await?;
    let Some(job) = db::studio::jobs::claim(&mut tx).await? else {
        tx.commit().await?;
        return Ok(Step::Idle);
    };
    tx.commit().await?;
    let outcome = studio::execute(state, &job).await;
    let mut tx = db::system_tx(&state.db).await?;
    let mut step = Step::Worked;
    match outcome {
        Ok(usage) => {
            db::studio::jobs::finish(
                &mut tx,
                job.id,
                None,
                (usage.input_tokens, usage.output_tokens),
            )
            .await?;
            if job.stage == "material"
                && db::studio::jobs::materials_done(&mut tx, job.design_id).await?
            {
                db::studio::designs::set_status(&mut tx, job.design_id, "materials_ready").await?;
            }
        }
        Err(Failure::Gateway(GatewayError::Unavailable)) if job.attempts < MAX_ATTEMPTS => {
            db::studio::jobs::requeue(&mut tx, job.id).await?;
            step = Step::Waiting;
        }
        // Phase 21: the own key's limit or credit - the job waits and resumes by itself.
        Err(Failure::Gateway(g)) if g.pause().is_some() => {
            pause(&mut tx, db::ai::Queue::Studio, job.id, g).await?;
        }
        // Phase 22: the teacher's own chat - the job waits for the pasted answer, and an answer
        // that did not pass the checks is asked for again, with the reason.
        Err(Failure::Paste(p)) => {
            db::studio::chat::park(&mut tx, job.id, &p.path, &p.task).await?;
        }
        Err(Failure::PasteInvalid(reason)) => {
            tracing::info!(job = %job.id, "pasted answer refused");
            db::studio::chat::refuse(&mut tx, job.id, &reason).await?;
        }
        Err(f) => {
            let code = if matches!(f, Failure::Missing) {
                "design_missing"
            } else {
                f.code()
            };
            tracing::warn!(job = %job.id, error = code, "studio job failed");
            db::studio::jobs::finish(&mut tx, job.id, Some(code), (0, 0)).await?;
        }
    }
    tx.commit().await?;
    Ok(step)
}
