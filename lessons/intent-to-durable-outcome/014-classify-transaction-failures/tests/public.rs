use rust_daily_lesson::{
    application::{reservations::reserve, ReservationError, StorageFailure},
    domain::{ReservationCommand, ReservationRequest},
    infrastructure::sqlite_repository::SqliteReservationRepository,
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};

async fn pool() -> SqlitePool {
    let options = SqliteConnectOptions::new()
        .filename(":memory:")
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .expect("in-memory SQLite should open");
    sqlx::raw_sql(rust_daily_lesson::infrastructure::inventory_row::SCHEMA)
        .execute(&pool)
        .await
        .expect("inventory migrations should apply");
    pool
}

async fn seed(pool: &SqlitePool) {
    sqlx::query("INSERT INTO inventory (item_id, available) VALUES (1, 5)")
        .execute(pool)
        .await
        .expect("inventory seed should insert");
}

async fn available(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT available FROM inventory WHERE item_id = 1")
        .fetch_one(pool)
        .await
        .expect("inventory should remain present")
}

async fn reservation_count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM reservations")
        .fetch_one(pool)
        .await
        .expect("reservation count should query")
}

fn command() -> ReservationCommand {
    ReservationCommand::try_from(ReservationRequest {
        item_id: 1,
        quantity: 3,
    })
    .expect("test request should be valid")
}

#[tokio::test]
async fn statement_failure_rolls_back_stock_and_maps_to_database_error() {
    let pool = pool().await;
    seed(&pool).await;
    sqlx::query(
        "CREATE TRIGGER reject_reservation BEFORE INSERT ON reservations \
         BEGIN SELECT RAISE(ABORT, 'injected insert failure'); END",
    )
    .execute(&pool)
    .await
    .expect("failure trigger should install");
    let repository = SqliteReservationRepository::new(pool.clone());

    let result = reserve(&repository, command()).await;

    assert_eq!(
        result,
        Err(ReservationError::Storage(StorageFailure::Database))
    );
    assert_eq!(available(&pool).await, 5);
    assert_eq!(reservation_count(&pool).await, 0);
}

#[tokio::test]
async fn deferred_commit_failure_is_unknown_and_not_retried() {
    let pool = pool().await;
    seed(&pool).await;
    sqlx::query(
        "CREATE TRIGGER inject_deferred_foreign_key_failure \
         AFTER INSERT ON reservations \
         BEGIN INSERT INTO reservations (item_id, quantity) VALUES (999, 1); END",
    )
    .execute(&pool)
    .await
    .expect("deferred constraint trigger should install");
    let repository = SqliteReservationRepository::new(pool.clone());

    let result = reserve(&repository, command()).await;

    assert_eq!(
        result,
        Err(ReservationError::Storage(
            StorageFailure::CommitOutcomeUnknown
        ))
    );
    // Unknown outcome: do not infer commit or rollback.
}

#[tokio::test]
async fn update_failure_rolls_back_and_allows_the_next_attempt() {
    let db = pool().await;
    seed(&db).await;
    sqlx::query("CREATE TRIGGER deny_update BEFORE UPDATE ON inventory BEGIN SELECT RAISE(ABORT, 'blocked'); END")
        .execute(&db).await.unwrap();
    let repo = SqliteReservationRepository::new(db.clone());
    assert_eq!(
        reserve(&repo, command()).await,
        Err(ReservationError::Storage(StorageFailure::Database))
    );
    assert_eq!(available(&db).await, 5);
    assert_eq!(reservation_count(&db).await, 0);
    sqlx::query("DROP TRIGGER deny_update")
        .execute(&db)
        .await
        .unwrap();
    assert!(reserve(&repo, command()).await.is_ok());
}

#[tokio::test]
async fn invalid_returned_id_rolls_back_both_writes() {
    let db = pool().await;
    seed(&db).await;
    sqlx::query("DROP TABLE reservations")
        .execute(&db)
        .await
        .unwrap();
    sqlx::query("CREATE TABLE reservations (reservation_id INTEGER NOT NULL DEFAULT -1, item_id INTEGER NOT NULL, quantity INTEGER NOT NULL)").execute(&db).await.unwrap();
    let repository = SqliteReservationRepository::new(db.clone());
    assert_eq!(
        reserve(&repository, command()).await,
        Err(ReservationError::Storage(StorageFailure::InvalidStoredData))
    );
    assert_eq!(available(&db).await, 5);
    assert_eq!(reservation_count(&db).await, 0);
}
