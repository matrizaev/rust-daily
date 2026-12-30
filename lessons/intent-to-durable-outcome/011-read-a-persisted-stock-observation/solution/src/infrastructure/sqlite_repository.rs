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
