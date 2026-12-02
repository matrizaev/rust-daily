use std::num::NonZeroU16;

use crate::{ActorId, ControllerId, Position, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservationError {
    UnknownController,
    UnknownActor(ActorId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ObservedLife {
    Alive(NonZeroU16),
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Liveness {
    Alive,
    Dead,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnActor {
    pub id: ActorId,
    pub position: Position,
    pub life: ObservedLife,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisibleActor {
    pub id: ActorId,
    pub position: Position,
    pub liveness: Liveness,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub own: OwnActor,
    pub target: VisibleActor,
}

impl World {
    pub fn observe(
        &self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<Observation, ObservationError> {
        todo!("capture the detached facts")
    }
}
