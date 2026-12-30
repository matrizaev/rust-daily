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
async fn deferred_reference_and_lookup_index() {
    let p = pool().await;
    let mut tx = p.begin().await.unwrap();
    sqlx::query("INSERT INTO reservations(item_id,quantity) VALUES(3,1)")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("INSERT INTO inventory(item_id,available) VALUES(3,9)")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let n:i64=sqlx::query_scalar("SELECT count(*) FROM pragma_index_list('reservations') AS idx JOIN pragma_index_info(idx.name) AS col WHERE col.name='item_id' AND col.seqno=0").fetch_one(&p).await.unwrap();
    assert!(n > 0);
}
