pub mod domain {
    use std::num::{NonZeroI64, NonZeroU32};



    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct ItemId(NonZeroI64);

    impl ItemId {
        pub fn new(value: i64) -> Option<Self> {
            NonZeroI64::new(value).filter(|value| value.get() > 0).map(Self)
        }

        pub fn value(self) -> i64 {
            self.0.get()
        }
    }

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub struct Quantity(NonZeroU32);

    impl Quantity {
        pub fn new(value: u32) -> Option<Self> {
            NonZeroU32::new(value).map(Self)
        }

        pub fn value(self) -> u32 {
            self.0.get()
        }
    }
}

pub mod application;
pub mod infrastructure {
    pub mod controlled_repository;
    pub mod inventory_row;
    pub mod sqlite_repository;
}
pub mod adapter {
    pub mod reservation_response;
}
