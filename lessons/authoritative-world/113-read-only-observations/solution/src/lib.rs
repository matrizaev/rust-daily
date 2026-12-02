use std::num::NonZeroU16;

mod world;
pub use world::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControllerId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Position {
    pub x: i16,
    pub y: i16,
}

#[derive(Debug, Clone, Copy)]
pub struct ActorSetup {
    pub controller: ControllerId,
    pub position: Position,
    pub health: NonZeroU16,
    pub attack_power: u16,
}

mod observation;
pub use observation::*;
