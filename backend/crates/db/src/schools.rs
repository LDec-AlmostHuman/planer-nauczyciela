//! Schools (tenants).

use crate::DbError;
use domain::School;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

/// Create a school and return it.
pub async fn create(conn: &mut PgConnection, name: &str) -> Result<School, DbError> {
    let id = Uuid::new_v4();
    let row = sqlx::query("INSERT INTO schools (id, name) VALUES ($1, $2) RETURNING created_at")
        .bind(id)
        .bind(name)
        .fetch_one(conn)
        .await?;
    Ok(School {
        id,
        name: name.to_string(),
        created_at: row.get("created_at"),
    })
}

/// Fetch one school.
pub async fn get(conn: &mut PgConnection, id: Uuid) -> Result<Option<School>, DbError> {
    let row = sqlx::query("SELECT id, name, created_at FROM schools WHERE id = $1")
        .bind(id)
        .fetch_optional(conn)
        .await?;
    Ok(row.map(|r| School {
        id: r.get("id"),
        name: r.get("name"),
        created_at: r.get("created_at"),
    }))
}

/// List all schools (vendor view).
pub async fn list(conn: &mut PgConnection) -> Result<Vec<School>, DbError> {
    let rows = sqlx::query("SELECT id, name, created_at FROM schools ORDER BY name")
        .fetch_all(conn)
        .await?;
    Ok(rows
        .into_iter()
        .map(|r| School {
            id: r.get("id"),
            name: r.get("name"),
            created_at: r.get("created_at"),
        })
        .collect())
}

/// Create a school with a given id (the id from a licence) unless it exists.
pub async fn ensure(conn: &mut PgConnection, id: Uuid, name: &str) -> Result<(), DbError> {
    sqlx::query("INSERT INTO schools (id, name) VALUES ($1, $2) ON CONFLICT (id) DO NOTHING")
        .bind(id)
        .bind(name)
        .execute(conn)
        .await?;
    Ok(())
}
