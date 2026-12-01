use std::time::Duration;

use application::{EmailTokensRepository, RepositoryError, SessionsRepository, UsersRepository};
use infra::{PgEmailTokensRepository, PgSessionsRepository, PgUsersRepository, run_migrations};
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

#[tokio::test]
async fn a_saved_user_reads_back_by_email() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool);

    let id = users
        .create("ana@example.com", "hash-a")
        .await
        .expect("create");
    let found = users
        .find_by_email("ana@example.com")
        .await
        .expect("find")
        .expect("user exists");
    assert_eq!(found.id, id);
    assert_eq!(found.email, "ana@example.com");
    assert_eq!(found.password_hash, "hash-a");
    assert!(!found.confirmed);
    assert!(
        users
            .find_by_email("bob@example.com")
            .await
            .expect("find")
            .is_none()
    );

    users.confirm(id).await.expect("confirm");
    let confirmed = users
        .find_by_email("ana@example.com")
        .await
        .expect("find")
        .expect("user");
    assert!(confirmed.confirmed);
}

#[tokio::test]
async fn a_second_user_with_the_same_email_is_refused() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool);

    users
        .create("ana@example.com", "hash-a")
        .await
        .expect("create");
    let taken = users.create("ana@example.com", "hash-b").await;
    assert_eq!(taken, Err(RepositoryError::Conflict));
}

#[tokio::test]
async fn an_expired_session_is_not_returned() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let sessions = PgSessionsRepository::new(pool);
    let id = users
        .create("ana@example.com", "hash-a")
        .await
        .expect("create");

    sessions
        .create("live", id, Duration::from_secs(60))
        .await
        .expect("session");
    sessions
        .create("old", id, Duration::ZERO)
        .await
        .expect("session");
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(sessions.find_user("live").await.expect("lookup"), Some(id));
    assert_eq!(sessions.find_user("old").await.expect("lookup"), None);
    assert_eq!(sessions.find_user("unknown").await.expect("lookup"), None);

    sessions.delete("live").await.expect("delete");
    assert_eq!(sessions.find_user("live").await.expect("lookup"), None);
}

#[tokio::test]
async fn an_email_token_works_once_and_not_after_it_expires() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let email_tokens = PgEmailTokensRepository::new(pool);
    let id = users
        .create("ana@example.com", "hash-a")
        .await
        .expect("create");

    email_tokens
        .create("mail", id, Duration::from_secs(60))
        .await
        .expect("token");
    email_tokens
        .create("stale", id, Duration::ZERO)
        .await
        .expect("token");
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(email_tokens.take("mail").await.expect("take"), Some(id));
    assert_eq!(email_tokens.take("mail").await.expect("take"), None);
    assert_eq!(email_tokens.take("stale").await.expect("take"), None);
}
