use application::{AppStateRepository, UsersRepository};
use domain::{AppState, Budget, BudgetType, SchemaVersion};
use infra::{PgAppStateRepository, PgUsersRepository, run_migrations};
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

fn state(salary: f64) -> AppState {
    AppState {
        version: SchemaVersion::V0,
        salary,
        budgets: vec![Budget {
            id: "1".to_owned(),
            name: "Travel".to_owned(),
            r#type: BudgetType::Percentage,
            value: 33.33,
            category: "Hobbies".to_owned(),
        }],
    }
}

#[tokio::test]
async fn user_b_reads_nothing_after_user_a_saved() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let app_states = PgAppStateRepository::new(pool);
    let ana = users.create("ana@example.com", "x").await.expect("ana");
    let bob = users.create("bob@example.com", "x").await.expect("bob");

    app_states.save(ana, &state(5000.05)).await.expect("save");

    assert_eq!(app_states.get(bob).await.expect("get"), None);
    let stored = app_states.get(ana).await.expect("get").expect("ana state");
    assert_eq!(stored.state, state(5000.05));
}

#[tokio::test]
async fn a_second_save_replaces_the_first() {
    let (_container, pool) = database().await;
    let users = PgUsersRepository::new(pool.clone());
    let app_states = PgAppStateRepository::new(pool);
    let ana = users.create("ana@example.com", "x").await.expect("ana");

    let first = app_states.save(ana, &state(1.0)).await.expect("first");
    let second = app_states
        .save(ana, &state(0.1 + 0.2))
        .await
        .expect("second");

    let stored = app_states.get(ana).await.expect("get").expect("state");
    assert_eq!(stored.state, state(0.1 + 0.2));
    assert_eq!(stored.updated_at, second.updated_at);
    assert!(second.updated_at >= first.updated_at);
    assert!(stored.updated_at.ends_with('Z'), "{}", stored.updated_at);
}
