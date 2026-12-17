//! Phase 23 Stage 3, step A3: the worker's part of the pupils' versions (`db::adapt::versions`).
//! One step makes one material of one version and puts the version back in the queue until every
//! material of the study set is made, so a lesson or a plan the teacher waits for goes first.
//! The gateway gets the lesson, the class's material and what helps the pupil - no register
//! number and no name, and the note and the topic PII-scrubbed.

use super::client::{GatewayError, call_job};
use super::failure::Failure;
use super::pii::scrub;
use super::worker::{MAX_ATTEMPTS, Step, pause};
use crate::state::AppState;
use catalog::pl;
use db::adapt::versions::{Of, Version};
use db::adapt::{version_queue, versions};
use db::studio::designs::Design;
use domain::ClassData;
use domain::adapt::task_version::{
    KIND, materials, merge, missing as missing_tasks, of_content, own_tasks, source,
};
use domain::adapt::version::{
    VersionLesson, VersionNeeds, VersionResult, VersionTask, kinds, of_kind,
};
use domain::generation::Usage;
use domain::homework::task::variant_for;
use serde_json::{Value, json};
use uuid::Uuid;

/// The lesson as the prompts say it.
pub fn lesson(design: &Design, class: &ClassData) -> VersionLesson {
    homework_lesson(&design.input.topic, class)
}

/// A homework (or a lesson) of a class by its title.
pub fn homework_lesson(title: &str, class: &ClassData) -> VersionLesson {
    let c = &class.input;
    VersionLesson {
        subject: scrub(pl::class_subject(&c.subject, c.subject_name.as_deref())),
        class: format!("{}, klasa {}", pl::school_type(&c.school_type), c.grade),
        stage: pl::pupils_stage(&c.school_type, c.grade, c.graduating),
        topic: scrub(title),
    }
}

/// What the version is made for.
pub fn needs(v: &Version) -> VersionNeeds {
    VersionNeeds {
        needs: v.needs.clone(),
        note: scrub(&v.note),
        choices: v.choices,
    }
}

/// The kinds of the study set the version does not have yet.
pub fn missing(study: &Value, v: &Version) -> Vec<String> {
    kinds(study)
        .into_iter()
        .filter(|k| of_kind(&v.materials, k).is_none())
        .collect()
}

/// `made` with one more material, in the study set's order.
pub fn with_kind(study: &Value, made: &Value, kind: &str, content: Value) -> Value {
    let items = kinds(study)
        .into_iter()
        .filter_map(|k| {
            let content = if k == kind {
                Some(&content)
            } else {
                of_kind(made, &k)
            }?;
            Some(json!({ "kind": k, "content": content }))
        })
        .collect();
    Value::Array(items)
}

/// What one step gave.
enum Outcome {
    /// The version's materials with one more, and whether none is left.
    Made(Value, bool, Usage),
    /// The teacher's assistant is their own chat: the version waits for its answer.
    Chat,
}

async fn execute(state: &AppState, v: &Version) -> Result<Outcome, Failure> {
    let design_id = match v.of {
        Of::Lesson(id) => id,
        Of::Homework(id) => return homework(state, v, id).await,
    };
    let mut tx = db::system_tx(&state.db).await?;
    let design = db::studio::designs::get(&mut tx, design_id)
        .await?
        .ok_or(Failure::Missing)?;
    let class_id = design.input.class_id.ok_or(Failure::Missing)?;
    let class = db::classes::get(&mut tx, class_id)
        .await?
        .ok_or(Failure::Missing)?;
    let study = versions::study(&mut tx, design_id)
        .await?
        .ok_or(Failure::Missing)?;
    let code = db::licences::covering_code(&mut tx, v.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(Failure::Gateway(GatewayError::LicenceRejected))?;
    let caller =
        super::stages::caller(state, &mut tx, v.school_id, design.teacher_id, code).await?;
    tx.commit().await?;
    let todo = missing(&study, v);
    let Some(kind) = todo.first() else {
        return Ok(Outcome::Made(v.materials.clone(), true, Usage::default()));
    };
    if design.via_chat || caller.chat() {
        return Ok(Outcome::Chat);
    }
    let task = VersionTask {
        lesson: lesson(&design, &class),
        kind: kind.clone(),
        source: of_kind(&study, kind).cloned().unwrap_or_default(),
        pupil: needs(v),
    };
    let id = v.id.to_string();
    let r: VersionResult = call_job(state, "/v1/tasks/studio-version", &caller, Some(&id), &task)
        .await
        .map_err(Failure::Gateway)?;
    let made = with_kind(&study, &v.materials, kind, r.content);
    Ok(Outcome::Made(made, todo.len() == 1, r.usage))
}

/// Step A5: the tasks of a homework the version does not have yet, all in one step.
async fn homework(state: &AppState, v: &Version, id: Uuid) -> Result<Outcome, Failure> {
    let mut tx = db::system_tx(&state.db).await?;
    let h = db::homework::assignments::by_id(&mut tx, id)
        .await?
        .ok_or(Failure::Missing)?;
    let class = db::classes::get(&mut tx, h.class_id)
        .await?
        .ok_or(Failure::Missing)?;
    let seat = db::adapt::profiles::of_seat(&mut tx, v.seat_id)
        .await?
        .ok_or(Failure::Missing)?;
    let code = db::licences::covering_code(&mut tx, v.school_id, &state.keys, (state.today)())
        .await?
        .ok_or(Failure::Gateway(GatewayError::LicenceRejected))?;
    let caller = super::stages::caller(state, &mut tx, v.school_id, h.created_by, code).await?;
    tx.commit().await?;
    let b = crate::routes::homework::teacher::built(&h).map_err(|_| Failure::Missing)?;
    let g = variant_for(seat.number, b.variants.len());
    let (group, key) = (&b.variants[g], &b.key[g]);
    let own = own_tasks(&v.materials);
    let todo = missing_tasks(&group.tasks, &own);
    if todo.is_empty() {
        return Ok(Outcome::Made(v.materials.clone(), true, Usage::default()));
    }
    if caller.chat() {
        return Ok(Outcome::Chat);
    }
    let task = VersionTask {
        lesson: homework_lesson(&h.title, &class),
        kind: KIND.into(),
        source: source(&group.tasks, &key.items, is_test(&h.source), &todo),
        pupil: needs(v),
    };
    let pid = v.id.to_string();
    let r: VersionResult = call_job(
        state,
        "/v1/tasks/studio-version",
        &caller,
        Some(&pid),
        &task,
    )
    .await
    .map_err(Failure::Gateway)?;
    let all = merge(&own, of_content(&r.content));
    let done = missing_tasks(&group.tasks, &all).is_empty();
    Ok(Outcome::Made(materials(&all), done, r.usage))
}

/// Anything but a karta pracy is a test: no hints are added to it.
pub fn is_test(homework_source: &str) -> bool {
    homework_source != "worksheet"
}

/// Make one material of the oldest waiting version.
pub async fn process(state: &AppState) -> Result<Step, db::DbError> {
    let mut tx = db::system_tx(&state.db).await?;
    let Some(v) = version_queue::claim(&mut tx).await? else {
        tx.commit().await?;
        return Ok(Step::Idle);
    };
    tx.commit().await?;
    let outcome = execute(state, &v).await;
    let mut tx = db::system_tx(&state.db).await?;
    let mut step = Step::Worked;
    match outcome {
        Ok(Outcome::Made(materials, done, u)) => {
            let tokens = (u.input_tokens, u.output_tokens);
            version_queue::made(&mut tx, v.id, &materials, done, tokens).await?;
        }
        Ok(Outcome::Chat) => version_queue::park(&mut tx, v.id).await?,
        Err(Failure::Gateway(GatewayError::Unavailable)) if v.attempts < MAX_ATTEMPTS => {
            version_queue::requeue(&mut tx, v.id).await?;
            step = Step::Waiting;
        }
        Err(Failure::Gateway(g)) if g.pause().is_some() => {
            pause(&mut tx, db::ai::Queue::Version, v.id, g).await?;
        }
        Err(f) => {
            let code = if matches!(f, Failure::Missing) {
                "design_missing"
            } else {
                f.code()
            };
            tracing::warn!(version = %v.id, error = code, "pupil's version failed");
            version_queue::fail(&mut tx, v.id, code).await?;
        }
    }
    tx.commit().await?;
    Ok(step)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_a_material_takes_its_place_in_the_study_sets_order() {
        let item = |k: &str, c: i32| json!({ "kind": k, "content": c });
        let study = json!([
            item("note", 1),
            item("worksheet", 2),
            item("exit_ticket", 3)
        ]);
        let one = with_kind(&study, &json!([]), "worksheet", json!(20));
        assert_eq!(one, json!([item("worksheet", 20)]));
        let two = with_kind(&study, &one, "note", json!(10));
        assert_eq!(two, json!([item("note", 10), item("worksheet", 20)]));
        let again = with_kind(&study, &two, "note", json!(11));
        assert_eq!(again, json!([item("note", 11), item("worksheet", 20)]));
    }
}
