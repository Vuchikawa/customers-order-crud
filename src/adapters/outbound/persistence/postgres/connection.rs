use std::time::Duration;

use sqlx::{Pool, Postgres, postgres::PgPoolOptions};

pub async fn create_pool(database_url: &str) -> Result<Pool<Postgres>, sqlx::Error> {
    // SQLx pool example: https://github.com/transact-rs/sqlx/blob/main/examples/postgres/axum-social-with-tests/src/main.rs
    PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(10))
        .connect(database_url)
        .await
}

pub async fn run_migrations(pool: &Pool<Postgres>) -> Result<(), sqlx::migrate::MigrateError> {
    // SQLx migration example: https://github.com/transact-rs/sqlx/blob/main/examples/postgres/axum-social-with-tests/src/main.rs
    sqlx::migrate!("./migrations").run(pool).await
}
