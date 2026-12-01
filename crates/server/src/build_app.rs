use std::sync::Arc;

use anyhow::Result;
use application::Accounts;
use axum::Router;
use finance_http::{ApiState, router};
use infra::{
    PgEmailTokensRepository, PgSessionsRepository, PgUsersRepository, SmtpEmailSender,
    run_migrations,
};
use sqlx::postgres::PgPoolOptions;

use crate::Config;

pub async fn build_app(config: &Config) -> Result<Router> {
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;
    run_migrations(&pool).await?;
    let accounts = Accounts::new(
        Arc::new(PgUsersRepository::new(pool.clone())),
        Arc::new(PgSessionsRepository::new(pool.clone())),
        Arc::new(PgEmailTokensRepository::new(pool)),
        Arc::new(SmtpEmailSender::new(config.smtp.clone())?),
    );
    Ok(router(ApiState::new(Arc::new(accounts))))
}
