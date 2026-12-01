use std::time::Duration;

use application::{
    AccessTokensRepository, AuthCodeRecord, AuthCodesRepository, OAuthClient,
    OAuthClientsRepository, UsersRepository,
};
use infra::{
    PgAccessTokensRepository, PgAuthCodesRepository, PgOAuthClientsRepository, PgUsersRepository,
    run_migrations,
};
use sqlx::PgPool;
use testcontainers_modules::postgres::Postgres;
use testcontainers_modules::testcontainers::ContainerAsync;
use testcontainers_modules::testcontainers::runners::AsyncRunner;

async fn database() -> (ContainerAsync<Postgres>, PgPool) {
    let container = Postgres::default()
        .start()
        .await
        .expect("postgres container");
    let port = container
        .get_host_port_ipv4(5432)
        .await
        .expect("postgres port");
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = PgPool::connect(&url).await.expect("pool");
    run_migrations(&pool).await.expect("migrations");
    (container, pool)
}

fn client() -> OAuthClient {
    OAuthClient {
        client_id: "client-1".to_owned(),
        redirect_uris: vec!["http://127.0.0.1:3333/callback".to_owned()],
    }
}

#[tokio::test]
async fn a_registered_client_reads_back() {
    let (_container, pool) = database().await;
    let clients = PgOAuthClientsRepository::new(pool);
    clients.create(&client()).await.expect("create");
    assert_eq!(
        clients.find("client-1").await.expect("find"),
        Some(client())
    );
    assert_eq!(clients.find("other").await.expect("find"), None);
}

#[tokio::test]
async fn an_expired_code_is_not_returned_and_a_live_one_works_once() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let clients = PgOAuthClientsRepository::new(pool.clone());
    let codes = PgAuthCodesRepository::new(pool);
    let user_id = users.create("ana@example.com", "x").await.expect("user");
    clients.create(&client()).await.expect("client");
    let record = AuthCodeRecord {
        client_id: "client-1".to_owned(),
        user_id,
        code_challenge: "challenge".to_owned(),
        redirect_uri: "http://127.0.0.1:3333/callback".to_owned(),
    };

    codes
        .create("live", &record, Duration::from_secs(600))
        .await
        .expect("live");
    codes
        .create("old", &record, Duration::ZERO)
        .await
        .expect("old");
    tokio::time::sleep(Duration::from_millis(20)).await;

    assert_eq!(codes.take("old").await.expect("take"), None);
    assert_eq!(codes.take("live").await.expect("take"), Some(record));
    assert_eq!(codes.take("live").await.expect("take"), None);
}

#[tokio::test]
async fn a_token_lookup_returns_its_user_id() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let clients = PgOAuthClientsRepository::new(pool.clone());
    let tokens = PgAccessTokensRepository::new(pool);
    let user_id = users.create("ana@example.com", "x").await.expect("user");
    clients.create(&client()).await.expect("client");

    tokens
        .create("tok", "client-1", user_id, Duration::from_secs(60))
        .await
        .expect("token");
    tokens
        .create("stale", "client-1", user_id, Duration::ZERO)
        .await
        .expect("token");
    tokio::time::sleep(Duration::from_millis(20)).await;

    assert_eq!(tokens.find_user("tok").await.expect("find"), Some(user_id));
    assert_eq!(tokens.find_user("stale").await.expect("find"), None);
    assert_eq!(tokens.find_user("nope").await.expect("find"), None);
}
