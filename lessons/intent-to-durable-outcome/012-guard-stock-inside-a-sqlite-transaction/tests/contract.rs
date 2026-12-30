use rust_daily_lesson::{
    domain::{ItemId, Quantity},
    infrastructure::sqlite_repository::decrement_stock,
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

#[tokio::test]
async fn conditional_debit_can_be_rolled_back() {
    let db = pool().await;
    seed(&db, 1, 5).await;
    seed(&db, 2, 9).await;
    let mut tx = db.begin().await.unwrap();
    let id = ItemId::new(1).unwrap();
    assert!(
        !decrement_stock(&mut tx, id, Quantity::new(6).unwrap())
            .await
            .unwrap()
    );
    assert!(
        decrement_stock(&mut tx, id, Quantity::new(5).unwrap())
            .await
            .unwrap()
    );
    let n: i64 = sqlx::query_scalar("SELECT available FROM inventory WHERE item_id=1")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(n, 0);
    let other: i64 = sqlx::query_scalar("SELECT available FROM inventory WHERE item_id=2")
        .fetch_one(&mut *tx)
        .await
        .unwrap();
    assert_eq!(other, 9);
    tx.rollback().await.unwrap();
    assert_eq!(available(&db, 1).await, 5);
}
