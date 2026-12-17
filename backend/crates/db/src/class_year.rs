//! Phase 24 D (Phase 20 revision 2, item 15): a class moved to the next school year, archived
//! classes. The rules of the new class itself are in `domain::class_year`.

use crate::DbError;
use domain::class_year::next_year_profile;
use domain::studio::ClassProfile;
use serde_json::Value;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use std::collections::HashMap;
use uuid::Uuid;

/// Lock the class row to the end of the transaction; true when it has no copy for the next
/// school year yet (a second click waits here, then sees the first copy).
pub async fn lock_unmoved(conn: &mut PgConnection, class_id: Uuid) -> Result<bool, DbError> {
    let moved: Option<Option<Uuid>> =
        sqlx::query_scalar("SELECT moved_to FROM classes WHERE id = $1 FOR UPDATE")
            .bind(class_id)
            .fetch_optional(conn)
            .await?;
    Ok(matches!(moved, Some(None)))
}

/// True while the assistant still works for the class: a plan or studio job not finished
/// (queued, running, or waiting for the teacher's chat answer). Its result would land in the old
/// class only, so the move waits for it.
pub async fn busy(conn: &mut PgConnection, class_id: Uuid) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM generation_jobs j JOIN programmes p ON p.id = j.programme_id \
             WHERE p.class_id = $1 AND j.status NOT IN ('done', 'failed')) \
         OR EXISTS (SELECT 1 FROM studio_jobs j JOIN lesson_designs d ON d.id = j.design_id \
             WHERE d.class_id = $1 AND j.status NOT IN ('done', 'failed'))",
    )
    .bind(class_id)
    .fetch_one(conn)
    .await?)
}

/// Copy what the teacher made for class `old` into the new class `new` (already inserted):
///
/// - the class profile for the new pupils (`next_year_profile`);
/// - the plan with its lessons and the teacher's edits, its unit materials and the podstawa
///   update notices still waiting for a decision; the lessons get dates when the caller lays
///   them on the new calendar;
/// - the studio lessons with their materials, linked to the new plan's lessons (Phase 22 F3:
///   the column and `input.lesson_id`), and the class files.
///
/// Left behind: the pupils' class code and shared lessons, the pupils' answers and a lesson still
/// collecting them (it has nothing but its topic yet), the roster and grades, the plan tracking
/// (lesson statuses, postponed slots), the version history and the jobs. Returns the new plan's
/// id, when the old class had one.
///
/// `new_text` (Phase 25 stage 4d, 2026-12-12): the new class follows the other primary text
/// (`catalog::primary::crosses`). Its plan's lessons come without their requirements - the same
/// codes name other requirements there - and the old text's update notices stay behind; the old
/// class keeps both.
pub async fn copy_work(
    conn: &mut PgConnection,
    old: Uuid,
    new: Uuid,
    new_text: bool,
) -> Result<Option<Uuid>, DbError> {
    let profile: Option<Json<ClassProfile>> =
        sqlx::query_scalar("SELECT studio_profile FROM classes WHERE id = $1")
            .bind(old)
            .fetch_one(&mut *conn)
            .await?;
    if let Some(Json(p)) = profile {
        crate::studio::profile::set(&mut *conn, new, &next_year_profile(&p)).await?;
    }
    let programme = copy_plan(&mut *conn, old, new, new_text).await?;
    let lessons = match programme {
        Some((from, to)) => lesson_map(&mut *conn, from, to).await?,
        None => HashMap::new(),
    };
    copy_designs(&mut *conn, old, new, &lessons).await?;
    sqlx::query(
        "INSERT INTO class_files (id, school_id, class_id, file_name, content_type, size, data, created_at) \
         SELECT gen_random_uuid(), school_id, $2, file_name, content_type, size, data, created_at \
         FROM class_files WHERE class_id = $1",
    )
    .bind(old)
    .bind(new)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "UPDATE classes SET moved_to = $2, moved_notice_hidden = false, updated_at = now() WHERE id = $1",
    )
    .bind(old)
    .bind(new)
    .execute(&mut *conn)
    .await?;
    Ok(programme.map(|(_, to)| to))
}

/// The plan, its lessons (undated, status "planned"), unit materials and pending podstawa
/// notices - for `new_text` lessons without requirements and no notices; returns (old plan id,
/// new plan id).
async fn copy_plan(
    conn: &mut PgConnection,
    old: Uuid,
    new: Uuid,
    new_text: bool,
) -> Result<Option<(Uuid, Uuid)>, DbError> {
    let Some(from): Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM programmes WHERE class_id = $1")
            .bind(old)
            .fetch_optional(&mut *conn)
            .await?
    else {
        return Ok(None);
    };
    let to = Uuid::new_v4();
    // The postponed slots are dates of the old year.
    sqlx::query(
        "INSERT INTO programmes (id, school_id, class_id, prompt, status, outline, reserve, lost_slots, \
         semester, brief, hours, via_chat, requirements_dropped) \
         SELECT $3, school_id, $2, prompt, status, outline, reserve, '[]', semester, brief, hours, via_chat, \
         $4 AND EXISTS (SELECT 1 FROM lessons WHERE programme_id = $1) \
         FROM programmes WHERE id = $1",
    )
    .bind(from)
    .bind(new)
    .bind(to)
    // Phase 25 B6: onto the new text the lessons come without requirements - offer the map.
    .bind(new_text)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO lessons (id, school_id, programme_id, seq, period_index, date, unit_index, topic, \
         objectives, activities, homework, ai_generated, edited, updated_at, status, status_note, \
         requirements, added, reading, culture_refs, cont) \
         SELECT gen_random_uuid(), school_id, $2, seq, period_index, NULL, unit_index, topic, \
         objectives, activities, homework, ai_generated, edited, updated_at, 'planned', NULL, \
         CASE WHEN $3 THEN '[]'::jsonb ELSE requirements END, added, reading, culture_refs, cont \
         FROM lessons WHERE programme_id = $1",
    )
    .bind(from)
    .bind(to)
    .bind(new_text)
    .execute(&mut *conn)
    .await?;
    sqlx::query(
        "INSERT INTO unit_materials (id, school_id, programme_id, unit_index, content, ai_generated, edited, updated_at) \
         SELECT gen_random_uuid(), school_id, $2, unit_index, content, ai_generated, edited, updated_at \
         FROM unit_materials WHERE programme_id = $1",
    )
    .bind(from)
    .bind(to)
    .execute(&mut *conn)
    .await?;
    // A notice names its lessons by number and topic, which the copy keeps; one of the old text
    // is no notice for a class on the new one.
    if new_text {
        return Ok(Some((from, to)));
    }
    sqlx::query(
        "INSERT INTO curriculum_updates (id, school_id, programme_id, document_id, diff, affected, status, created_at) \
         SELECT gen_random_uuid(), school_id, $2, document_id, diff, affected, status, created_at \
         FROM curriculum_updates WHERE programme_id = $1 AND status = 'pending'",
    )
    .bind(from)
    .bind(to)
    .execute(&mut *conn)
    .await?;
    Ok(Some((from, to)))
}

/// Old lesson id -> its copy (the same place in the plan).
async fn lesson_map(
    conn: &mut PgConnection,
    from: Uuid,
    to: Uuid,
) -> Result<HashMap<Uuid, Uuid>, DbError> {
    let rows = sqlx::query(
        "SELECT o.id AS old_id, n.id AS new_id FROM lessons o \
         JOIN lessons n ON n.programme_id = $2 AND n.seq = o.seq WHERE o.programme_id = $1",
    )
    .bind(from)
    .bind(to)
    .fetch_all(conn)
    .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("old_id"), r.get("new_id")))
        .collect())
}

/// The studio lessons of the class (not those still collecting the old pupils' answers) with
/// their materials.
async fn copy_designs(
    conn: &mut PgConnection,
    old: Uuid,
    new: Uuid,
    lessons: &HashMap<Uuid, Uuid>,
) -> Result<(), DbError> {
    let rows = sqlx::query(
        "SELECT id, lesson_id, input FROM lesson_designs WHERE class_id = $1 AND status <> 'collecting' \
         ORDER BY created_at",
    )
    .bind(old)
    .fetch_all(&mut *conn)
    .await?;
    for r in rows {
        let from: Uuid = r.get("id");
        let to = Uuid::new_v4();
        let link: Option<Uuid> = r
            .get::<Option<Uuid>, _>("lesson_id")
            .and_then(|l| lessons.get(&l).copied());
        let Json(input): Json<Value> = r.get("input");
        let input = design_input(input, new, lessons)?;
        sqlx::query(
            "INSERT INTO lesson_designs (id, school_id, teacher_id, class_id, lesson_id, input, status, \
             proposal, variants, created_at, updated_at, impacts, review, proposal_edited, final_at, via_chat) \
             SELECT $2, school_id, teacher_id, $3, $4, $5, status, proposal, variants, created_at, now(), \
             impacts, review, proposal_edited, final_at, via_chat FROM lesson_designs WHERE id = $1",
        )
        .bind(from)
        .bind(to)
        .bind(new)
        .bind(link)
        .bind(Json(&input))
        .execute(&mut *conn)
        .await?;
        sqlx::query(
            "INSERT INTO lesson_materials (design_id, school_id, kind, content, ai_generated, edited, \
             updated_at, locked, locked_items, approved, doc_error, doc_checked_at) \
             SELECT $2, school_id, kind, content, ai_generated, edited, updated_at, locked, locked_items, \
             approved, doc_error, doc_checked_at FROM lesson_materials WHERE design_id = $1",
        )
        .bind(from)
        .bind(to)
        .execute(&mut *conn)
        .await?;
    }
    Ok(())
}

/// A design's request in the new class: its class, the copy of the plan lesson it was made from
/// (a lesson no longer in the plan stays as it was - Phase 22 F3 only reads it as "made from a
/// plan lesson"), and the class profile it saw without the old pupils. Changed as JSON, so no
/// field of the request is lost on the way.
fn design_input(
    mut input: Value,
    class: Uuid,
    lessons: &HashMap<Uuid, Uuid>,
) -> Result<Value, DbError> {
    let corrupt = |e: serde_json::Error| DbError::Corrupt(e.to_string());
    input["class_id"] = Value::String(class.to_string());
    let lesson = input
        .get("lesson_id")
        .and_then(Value::as_str)
        .and_then(|s| s.parse::<Uuid>().ok())
        .and_then(|l| lessons.get(&l));
    if let Some(l) = lesson {
        input["lesson_id"] = Value::String(l.to_string());
    }
    if let Some(p) = input.get("profile").filter(|p| !p.is_null()) {
        let p: ClassProfile = serde_json::from_value(p.clone()).map_err(corrupt)?;
        input["profile"] = serde_json::to_value(next_year_profile(&p)).map_err(corrupt)?;
    }
    Ok(input)
}

/// Archive a class or bring it back.
pub async fn set_archived(
    conn: &mut PgConnection,
    id: Uuid,
    archived: bool,
) -> Result<bool, DbError> {
    let res = sqlx::query(
        "UPDATE classes SET archived_at = CASE WHEN $2 THEN coalesce(archived_at, now()) END, \
         updated_at = now() WHERE id = $1",
    )
    .bind(id)
    .bind(archived)
    .execute(conn)
    .await?;
    Ok(res.rows_affected() == 1)
}

/// "Zostaw": the old class stops showing the notice about its new version.
pub async fn hide_notice(conn: &mut PgConnection, id: Uuid) -> Result<bool, DbError> {
    let res = sqlx::query("UPDATE classes SET moved_notice_hidden = true WHERE id = $1")
        .bind(id)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_a_design_request_follows_its_class_and_lesson() {
        let (class, l_old, l_new, gone) = (
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
            Uuid::new_v4(),
        );
        let map = HashMap::from([(l_old, l_new)]);
        let input = json!({ "class_id": Uuid::new_v4(), "lesson_id": l_old, "topic": "Inwokacja",
            "profile": { "students_count": 28, "needs_note": "dwie osoby: krótsze polecenia",
                         "lesson_minutes": 45, "equipment": ["projector"] },
            "future_field": 1 });
        let out = design_input(input, class, &map).unwrap();
        assert_eq!(out["class_id"], json!(class));
        assert_eq!(out["lesson_id"], json!(l_new));
        assert_eq!(out["profile"]["students_count"], Value::Null);
        assert_eq!(out["profile"]["needs_note"], Value::Null);
        assert_eq!(out["profile"]["lesson_minutes"], json!(45));
        assert_eq!(out["future_field"], json!(1), "nothing else is lost");
        // A lesson no longer in the plan keeps its id; a quick lesson has none.
        let out = design_input(json!({ "lesson_id": gone }), class, &map).unwrap();
        assert_eq!(out["lesson_id"], json!(gone));
        let out = design_input(json!({ "profile": null }), class, &map).unwrap();
        assert!(out.get("lesson_id").is_none() && out["profile"].is_null());
    }
}
