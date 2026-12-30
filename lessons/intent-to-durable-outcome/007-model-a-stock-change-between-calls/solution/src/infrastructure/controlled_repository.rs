use std::sync::Mutex;
use crate::domain::ItemId;

struct State {
    available: u32,
    next_reservation_id: i64,
    commit_calls: usize,
}

pub struct ControlledRepository {
    item_id: ItemId,
    observed_available: u32,
    state: Mutex<State>,
}

impl ControlledRepository {
    pub fn new(item_id: ItemId, observed_available: u32, current_available: u32) -> Self {
        Self {
            item_id,
            observed_available,
            state: Mutex::new(State {
                available: current_available,
                next_reservation_id: 1,
                commit_calls: 0,
            }),
        }
    }

    pub fn observation(&self) -> crate::domain::InventoryObservation {
        crate::domain::InventoryObservation::new(self.item_id, self.observed_available)
    }

    pub fn current_available(&self) -> u32 {
        self.state
            .lock()
            .expect("controlled repository lock should work")
            .available
    }

    pub fn commit_calls(&self) -> usize {
        self.state
            .lock()
            .expect("controlled repository lock should work")
            .commit_calls
    }
}
