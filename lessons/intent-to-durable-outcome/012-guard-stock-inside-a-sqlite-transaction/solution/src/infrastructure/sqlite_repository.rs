use std::future::Future;
use sqlx::SqlitePool;

use crate::{
    application::StorageFailure,
    domain::{InventoryObservation, ItemId},
    infrastructure::inventory_row::decode_inventory_row,
};

pub struct SqliteReservationRepository {
    pool: SqlitePool,
}

impl SqliteReservationRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl SqliteReservationRepository {
    pub fn observe(
        &self,
        item_id: ItemId,
    ) -> impl Future<Output = Result<Option<InventoryObservation>, StorageFailure>> + Send {
        async move {
            let row = sqlx::query("SELECT item_id, available FROM inventory WHERE item_id = ?")
                .bind(item_id.value())
                .fetch_optional(&self.pool)
                .await
                .map_err(|_| StorageFailure::Database)?;

            row.map(decode_inventory_row).transpose()
        }
    }

}

pub async fn decrement_stock(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    item: ItemId,
    quantity: crate::domain::Quantity,
) -> Result<bool, sqlx::Error> {
    let units = i64::from(quantity.value());
    let update = sqlx::query(
        "UPDATE inventory SET available = available - ? \
         WHERE item_id = ? AND available >= ?",
    )
    .bind(units)
    .bind(item.value())
    .bind(units)
    .execute(&mut **tx)
    .await?;
    Ok(update.rows_affected() == 1)
}
