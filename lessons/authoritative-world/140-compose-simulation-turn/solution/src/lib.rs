use std::num::NonZeroU16;

mod world;
pub use world::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActorId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControllerId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

impl Position {
    pub fn manhattan_distance(self, other: Self) -> u32 {
        u32::from(self.x.abs_diff(other.x)) + u32::from(self.y.abs_diff(other.y))
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ActorSetup {
    pub controller: ControllerId,
    pub mode: ControlMode,
    pub position: Position,
    pub health: NonZeroU16,
    pub attack_power: u16,
    pub armor: u16,
    pub exposed: bool,
    pub potential_drop: Option<Item>,
}

mod observation;
pub use observation::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    IronOre,
    Hide,
}

mod combat;
pub use combat::*;

mod worker;
pub use worker::*;

mod publication;
pub use publication::*;

mod turn;
pub use turn::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlMode {
    External,
    Autonomous { target: Option<ActorId> },
}
