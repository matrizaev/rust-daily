use std::num::NonZeroI64;
use crate::domain::{ItemId, Quantity};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservationId(NonZeroI64);

impl ReservationId {
    pub fn new(value: i64) -> Option<Self> {
        NonZeroI64::new(value).filter(|value| value.get() > 0).map(Self)
    }

    pub fn value(self) -> i64 {
        self.0.get()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReservationReceipt {
    reservation_id: ReservationId,
    item_id: ItemId,
    quantity: Quantity,
}

impl ReservationReceipt {
    pub fn new(
        reservation_id: ReservationId,
        item_id: ItemId,
        quantity: Quantity,
    ) -> Self {
        Self {
            reservation_id,
            item_id,
            quantity,
        }
    }

    pub fn reservation_id(&self) -> ReservationId {
        self.reservation_id
    }

    pub fn item_id(&self) -> ItemId {
        self.item_id
    }

    pub fn quantity(&self) -> Quantity {
        self.quantity
    }
}
