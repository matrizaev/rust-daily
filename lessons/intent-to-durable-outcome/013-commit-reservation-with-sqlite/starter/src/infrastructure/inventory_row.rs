pub const SCHEMA: &str = r#"
CREATE TABLE inventory (
    item_id INTEGER NOT NULL PRIMARY KEY CHECK (item_id > 0),
    available INTEGER NOT NULL CHECK (available >= 0)
);

CREATE TABLE reservations (
    reservation_id INTEGER PRIMARY KEY AUTOINCREMENT,
    item_id INTEGER NOT NULL REFERENCES inventory(item_id) DEFERRABLE INITIALLY DEFERRED,
    quantity INTEGER NOT NULL CHECK (quantity > 0)
);

CREATE INDEX reservations_item_id_idx ON reservations(item_id);
"#;

use sqlx::{FromRow, sqlite::SqliteRow};

use crate::{
    application::StorageFailure,
    domain::{InventoryObservation, ItemId},
};

#[derive(FromRow)]
struct InventoryRow {
    item_id: i64,
    available: i64,
}

impl TryFrom<InventoryRow> for InventoryObservation {
    type Error = StorageFailure;

    fn try_from(row: InventoryRow) -> Result<Self, Self::Error> {
        let item_id = ItemId::new(row.item_id).ok_or(StorageFailure::InvalidStoredData)?;
        let available = u32::try_from(row.available)
            .map_err(|_| StorageFailure::InvalidStoredData)?;
        Ok(InventoryObservation::new(item_id, available))
    }
}

pub fn decode_inventory_row(
    row: SqliteRow,
) -> Result<InventoryObservation, StorageFailure> {
    let row = InventoryRow::from_row(&row).map_err(|_| StorageFailure::InvalidStoredData)?;
    row.try_into()
}
