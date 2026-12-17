//! Class roster storage (Phase 12, COMPLIANCE-REVIEW: CR-01). Deleted with the class, on request,
//! and 60 days after the end of the class's school year (31 August of its second year).

use crate::DbError;
use chrono::NaiveDate;
use domain::roster::{Student, StudentInput};
use sqlx::postgres::PgRow;
use sqlx::types::Json;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Days the roster is kept after the school year ended.
pub const KEEP_DAYS: i32 = 60;

fn map(r: &PgRow) -> Student {
    Student {
        id: r.get("id"),
        input: StudentInput {
            name: r.get("name"),
            needs: r.get::<Json<Vec<String>>, _>("needs").0,
            support: r.get("support"),
            ipet: r.get("ipet"),
            note: r.get("note"),
        },
    }
}

/// Students of a class, by name.
pub async fn list(conn: &mut PgConnection, class_id: Uuid) -> Result<Vec<Student>, DbError> {
    let rows = sqlx::query("SELECT id, name, needs, support, ipet, note FROM class_students WHERE class_id = $1 ORDER BY name, created_at")
        .bind(class_id)
        .fetch_all(conn)
        .await?;
    Ok(rows.iter().map(map).collect())
}

/// Add a student.
pub async fn add(
    conn: &mut PgConnection,
    school_id: Uuid,
    class_id: Uuid,
    s: &StudentInput,
) -> Result<Uuid, DbError> {
    let id = Uuid::new_v4();
    sqlx::query("INSERT INTO class_students (id, school_id, class_id, name, needs, support, ipet, note) VALUES ($1,$2,$3,$4,$5,$6,$7,$8)")
        .bind(id)
        .bind(school_id)
        .bind(class_id)
        .bind(s.name.trim())
        .bind(Json(&s.needs))
        .bind(&s.support)
        .bind(s.ipet)
        .bind(s.note.as_deref().map(str::trim).filter(|n| !n.is_empty()))
        .execute(conn)
        .await?;
    Ok(id)
}

/// Change a student of the class.
pub async fn update(
    conn: &mut PgConnection,
    class_id: Uuid,
    id: Uuid,
    s: &StudentInput,
) -> Result<bool, DbError> {
    let res = sqlx::query("UPDATE class_students SET name = $3, needs = $4, support = $5, ipet = $6, note = $7 WHERE id = $1 AND class_id = $2")
        .bind(id)
        .bind(class_id)
        .bind(s.name.trim())
        .bind(Json(&s.needs))
        .bind(&s.support)
        .bind(s.ipet)
        .bind(s.note.as_deref().map(str::trim).filter(|n| !n.is_empty()))
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// Remove one student (their grades go with them).
pub async fn delete(conn: &mut PgConnection, class_id: Uuid, id: Uuid) -> Result<bool, DbError> {
    let res = sqlx::query("DELETE FROM class_students WHERE id = $1 AND class_id = $2")
        .bind(id)
        .bind(class_id)
        .execute(conn)
        .await?;
    Ok(res.rows_affected() == 1)
}

/// Remove the whole list of a class.
pub async fn clear(conn: &mut PgConnection, class_id: Uuid) -> Result<u64, DbError> {
    Ok(
        sqlx::query("DELETE FROM class_students WHERE class_id = $1")
            .bind(class_id)
            .execute(conn)
            .await?
            .rows_affected(),
    )
}

/// Delete rosters of classes whose school year ended more than [`KEEP_DAYS`] days before `today`
/// (system transaction). School year "2026/2027" ends on 31 August 2027.
pub async fn cleanup(conn: &mut PgConnection, today: NaiveDate) -> Result<u64, DbError> {
    Ok(sqlx::query(
        "DELETE FROM class_students s USING classes c WHERE s.class_id = c.id \
         AND make_date(split_part(c.school_year, '/', 2)::int, 8, 31) + $1 < $2",
    )
    .bind(KEEP_DAYS)
    .bind(today)
    .execute(conn)
    .await?
    .rows_affected())
}
