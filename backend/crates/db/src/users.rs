//! Users. Password hashes never leave this module except for login verification.

use crate::DbError;
use domain::{Role, User};
use sqlx::postgres::PgRow;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

const COLS: &str =
    "id, school_id, email, full_name, role, must_change_password, ui_level, material_styles";

fn map(r: &PgRow) -> Result<User, DbError> {
    let role: String = r.get("role");
    Ok(User {
        id: r.get("id"),
        school_id: r.get("school_id"),
        email: r.get("email"),
        full_name: r.get("full_name"),
        role: Role::parse(&role).ok_or_else(|| DbError::Corrupt(format!("role {role}")))?,
        must_change_password: r.get("must_change_password"),
        ui_level: r.get("ui_level"),
        // Unreadable saved defaults are dropped rather than locking the user out.
        material_styles: serde_json::from_value(r.get("material_styles")).unwrap_or_default(),
    })
}

/// Data for a new user.
pub struct NewUser<'a> {
    /// School; `None` only for super admins.
    pub school_id: Option<Uuid>,
    /// Login e-mail (stored lowercase).
    pub email: &'a str,
    /// Display name.
    pub full_name: &'a str,
    /// Role.
    pub role: Role,
    /// Argon2 hash.
    pub password_hash: &'a str,
    /// Force password change on first login.
    pub must_change_password: bool,
}

/// Insert a user.
pub async fn create(conn: &mut PgConnection, u: &NewUser<'_>) -> Result<User, DbError> {
    let sql = format!(
        "INSERT INTO users (id, school_id, email, full_name, role, password_hash, must_change_password) \
         VALUES ($1, $2, lower($3), $4, $5, $6, $7) RETURNING {COLS}"
    );
    let row = sqlx::query(&sql)
        .bind(Uuid::new_v4())
        .bind(u.school_id)
        .bind(u.email)
        .bind(u.full_name)
        .bind(u.role.as_str())
        .bind(u.password_hash)
        .bind(u.must_change_password)
        .fetch_one(conn)
        .await?;
    map(&row)
}

/// Find an active user and their password hash by e-mail (login).
pub async fn find_for_login(
    conn: &mut PgConnection,
    email: &str,
) -> Result<Option<(User, String)>, DbError> {
    let sql = format!("SELECT {COLS}, password_hash FROM users WHERE email = lower($1) AND active");
    let row = sqlx::query(&sql).bind(email).fetch_optional(conn).await?;
    row.map(|r| Ok((map(&r)?, r.get("password_hash"))))
        .transpose()
}

/// Fetch a user by id with password hash (password change).
pub async fn get_with_hash(
    conn: &mut PgConnection,
    id: Uuid,
) -> Result<Option<(User, String)>, DbError> {
    let sql = format!("SELECT {COLS}, password_hash FROM users WHERE id = $1 AND active");
    let row = sqlx::query(&sql).bind(id).fetch_optional(conn).await?;
    row.map(|r| Ok((map(&r)?, r.get("password_hash"))))
        .transpose()
}

/// List users of the current tenant scope.
pub async fn list_for_school(
    conn: &mut PgConnection,
    school_id: Uuid,
) -> Result<Vec<User>, DbError> {
    let sql =
        format!("SELECT {COLS} FROM users WHERE school_id = $1 AND active ORDER BY full_name");
    let rows = sqlx::query(&sql).bind(school_id).fetch_all(conn).await?;
    rows.iter().map(map).collect()
}

/// Phase 24 E: count every active account of a school (an individual teacher licence's limit -
/// each of its users is a teacher and an admin).
pub async fn count_users(conn: &mut PgConnection, school_id: Uuid) -> Result<i64, DbError> {
    Ok(
        sqlx::query_scalar("SELECT count(*) FROM users WHERE school_id = $1 AND active")
            .bind(school_id)
            .fetch_one(conn)
            .await?,
    )
}

/// Count active teachers of a school (licence limit).
pub async fn count_teachers(conn: &mut PgConnection, school_id: Uuid) -> Result<i64, DbError> {
    Ok(sqlx::query_scalar(
        "SELECT count(*) FROM users WHERE school_id = $1 AND role = 'teacher' AND active",
    )
    .bind(school_id)
    .fetch_one(conn)
    .await?)
}

/// Replace a password hash and clear the forced-change flag.
pub async fn set_password(conn: &mut PgConnection, id: Uuid, hash: &str) -> Result<(), DbError> {
    sqlx::query("UPDATE users SET password_hash = $2, must_change_password = false WHERE id = $1")
        .bind(id)
        .bind(hash)
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 21 (the pilot teacher: "wybierz wzór"): the wzór of each material, the default for the next lesson.
pub async fn set_material_styles(
    conn: &mut PgConnection,
    id: Uuid,
    styles: &domain::studio::styles::Styles,
) -> Result<(), DbError> {
    sqlx::query("UPDATE users SET material_styles = $2 WHERE id = $1")
        .bind(id)
        .bind(sqlx::types::Json(styles))
        .execute(conn)
        .await?;
    Ok(())
}

/// Phase 21: the user's interface level (`domain::UI_LEVELS`).
pub async fn set_ui_level(conn: &mut PgConnection, id: Uuid, level: &str) -> Result<(), DbError> {
    sqlx::query("UPDATE users SET ui_level = $2 WHERE id = $1")
        .bind(id)
        .bind(level)
        .execute(conn)
        .await?;
    Ok(())
}
