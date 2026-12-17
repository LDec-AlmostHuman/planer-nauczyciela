//! Connection pools, migrations and tenant-scoped transactions.

use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::{Postgres, Transaction};
use thiserror::Error;
use uuid::Uuid;

/// Shared pool type.
pub type Db = PgPool;
/// Transaction type used by repositories.
pub type Tx = Transaction<'static, Postgres>;

/// Database errors.
#[derive(Debug, Error)]
pub enum DbError {
    /// Any sqlx error.
    #[error(transparent)]
    Sqlx(#[from] sqlx::Error),
    /// Migration failure.
    #[error(transparent)]
    Migrate(#[from] sqlx::migrate::MigrateError),
    /// Stored value could not be mapped to a domain type.
    #[error("corrupt row: {0}")]
    Corrupt(String),
}

/// Connect a pool.
pub async fn connect(url: &str, max: u32) -> Result<Db, DbError> {
    Ok(PgPoolOptions::new()
        .max_connections(max)
        .connect(url)
        .await?)
}

/// Is the database answering? (Phase 15 status lights; touches no table, so RLS does not matter.)
pub async fn ping(pool: &Db) -> bool {
    sqlx::query("select 1").execute(pool).await.is_ok()
}

/// Run embedded migrations. Must use the owner role.
pub async fn migrate(pool: &Db) -> Result<(), DbError> {
    sqlx::migrate!("../../migrations").run(pool).await?;
    Ok(())
}

/// Begin a transaction scoped to one school (row-level security applies).
pub async fn tenant_tx(pool: &Db, school_id: Uuid) -> Result<Tx, DbError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.school_id', $1, true)")
        .bind(school_id.to_string())
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}

/// Begin a system transaction that bypasses tenant policies (login, sessions, vendor tasks).
pub async fn system_tx(pool: &Db) -> Result<Tx, DbError> {
    let mut tx = pool.begin().await?;
    sqlx::query("SELECT set_config('app.bypass', 'on', true)")
        .execute(&mut *tx)
        .await?;
    Ok(tx)
}
