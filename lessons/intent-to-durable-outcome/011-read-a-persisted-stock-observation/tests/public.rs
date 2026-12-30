use rust_daily_lesson::{
    application::{CommitOutcome, ReservationRepository, reservations::reserve},
    domain::{ItemId, ReservationCommand, ReservationIntent, ReservationRequest, policy::decide},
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

async fn seed(pool: &SqlitePool, item_id: i64, available: i64) {
    sqlx::query("INSERT INTO inventory (item_id, available) VALUES (?, ?)")
        .bind(item_id)
        .bind(available)
        .execute(pool)
        .await
        .expect("inventory seed should insert");
}

async fn available(pool: &SqlitePool, item_id: i64) -> i64 {
    sqlx::query_scalar("SELECT available FROM inventory WHERE item_id = ?")
        .bind(item_id)
        .fetch_one(pool)
        .await
        .expect("inventory row should exist")
}

async fn reservation_count(pool: &SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM reservations")
        .fetch_one(pool)
        .await
        .expect("reservation count should query")
}

fn command(item: i64, amount: u32) -> ReservationCommand {
    ReservationCommand::try_from(ReservationRequest {
        item_id: item,
        quantity: amount,
    })
    .expect("test request should be valid")
}

fn item_id(value: i64) -> ItemId {
    ItemId::new(value).expect("test item id should be positive")
}

#[tokio::test]
async fn observation_reads_and_decodes_persisted_inventory() {
    let pool = pool().await;
    seed(&pool, 1, 5).await;
    let repository = SqliteReservationRepository::new(pool);

    let observation = repository
        .observe(item_id(1))
        .await
        .expect("database read should succeed");

    assert!(repository.observe(item_id(99)).await.unwrap().is_none());
    assert_eq!(observation.unwrap().available(), 5);
}

#[tokio::test]
async fn bad_inventory_is_distinct_from_an_unavailable_table() {
    use rust_daily_lesson::application::StorageFailure;
    let db = pool().await;
    let repo = SqliteReservationRepository::new(db.clone());
    seed(&db, 7, i64::from(u32::MAX) + 1).await;
    assert_eq!(
        repo.observe(item_id(7)).await,
        Err(StorageFailure::InvalidStoredData)
    );
    sqlx::query("DROP TABLE inventory")
        .execute(&db)
        .await
        .unwrap();
    assert_eq!(
        repo.observe(item_id(7)).await,
        Err(StorageFailure::Database)
    );
}
