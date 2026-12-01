use std::sync::Arc;

use anyhow::Result;
use application::{Accounts, AppStates, OAuth};
use axum::Router;
use axum::http::{HeaderValue, Method, header};
use finance_http::{ApiState, router};
use infra::{
    PgAccessTokensRepository, PgAppStateRepository, PgAuthCodesRepository, PgEmailTokensRepository,
    PgOAuthClientsRepository, PgSessionsRepository, PgUsersRepository, SmtpEmailSender,
    run_migrations,
};
use mcp::{McpState, mcp_router};
use sqlx::postgres::PgPoolOptions;
use tower_http::cors::CorsLayer;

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
        Arc::new(PgEmailTokensRepository::new(pool.clone())),
        Arc::new(SmtpEmailSender::new(config.smtp.clone())?),
    );
    let oauth = OAuth::new(
        Arc::new(PgOAuthClientsRepository::new(pool.clone())),
        Arc::new(PgAuthCodesRepository::new(pool.clone())),
        Arc::new(PgAccessTokensRepository::new(pool.clone())),
    );
    let accounts: Arc<dyn application::AccountsService> = Arc::new(accounts);
    let oauth: Arc<dyn application::OAuthService> = Arc::new(oauth);
    let app_states: Arc<dyn application::AppStatesService> =
        Arc::new(AppStates::new(Arc::new(PgAppStateRepository::new(pool))));
    let mcp = mcp_router(McpState {
        accounts: accounts.clone(),
        oauth: oauth.clone(),
        app_states: app_states.clone(),
        public_url: config.public_url.clone(),
    });
    let origins = config
        .cors_origins
        .iter()
        .map(|origin| HeaderValue::from_str(origin))
        .collect::<Result<Vec<_>, _>>()?;
    let cors = CorsLayer::new()
        .allow_origin(origins)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);
    Ok(router(ApiState::new(
        accounts,
        app_states,
        oauth,
        &config.public_url,
    ))
    .merge(mcp)
    .layer(cors))
}
