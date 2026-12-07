//! Connection pool, migrations and demo-data reset.

use sqlx::postgres::{PgPool, PgPoolOptions};

use crate::schema::admin;

/// The seed migration – also re-executed by [`reset`].
pub const SEED_SQL: &str = include_str!("../../migrations/20260101000002_seed.sql");

pub async fn connect(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(std::time::Duration::from_secs(10))
        .connect(url)
        .await
}

/// Applies `migrations/*.sql` (schema + seed). Already-applied files are skipped.
pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations").run(pool).await
}

/// Deletes every row and loads the seed data again (demo mode "Reset data").
pub async fn reset(pool: &PgPool) -> Result<(), sqlx::Error> {
    let mut tx = pool.begin().await?;
    sqlx::raw_sql(admin::TRUNCATE_ALL).execute(&mut *tx).await?;
    sqlx::raw_sql(SEED_SQL).execute(&mut *tx).await?;
    tx.commit().await
}
