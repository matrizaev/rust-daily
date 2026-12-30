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

#[tokio::test]
async fn protects_inventory() {
    let db = pool().await;
    sqlx::query("INSERT INTO inventory(item_id,available) VALUES(1,3)")
        .execute(&db)
        .await
        .unwrap();
    for statement in [
        "INSERT INTO inventory(item_id,available) VALUES(2,NULL)",
        "INSERT INTO reservations(item_id,quantity) VALUES(NULL,1)",
        "INSERT INTO reservations(item_id,quantity) VALUES(1,NULL)",
        "INSERT INTO inventory(item_id,available) VALUES(0,1)",
        "UPDATE inventory SET available=-1",
        "INSERT INTO reservations(item_id,quantity) VALUES(1,0)",
        "INSERT INTO reservations(item_id,quantity) VALUES(2,1)",
    ] {
        assert!(
            sqlx::query(statement).execute(&db).await.is_err(),
            "{statement}"
        );
    }
    sqlx::query("INSERT INTO reservations(item_id,quantity) VALUES(1,2)")
        .execute(&db)
        .await
        .unwrap();
}

#[tokio::test]
async fn deleted_reservation_ids_are_not_reused() {
    let db = pool().await;
    sqlx::query("INSERT INTO inventory(item_id,available) VALUES(1,3)")
        .execute(&db)
        .await
        .unwrap();
    let insert = "INSERT INTO reservations(item_id,quantity) VALUES(1,1) RETURNING reservation_id";
    let first: i64 = sqlx::query_scalar(insert).fetch_one(&db).await.unwrap();
    sqlx::query("DELETE FROM reservations")
        .execute(&db)
        .await
        .unwrap();
    let next: i64 = sqlx::query_scalar(insert).fetch_one(&db).await.unwrap();
    assert!(next > first);
}
