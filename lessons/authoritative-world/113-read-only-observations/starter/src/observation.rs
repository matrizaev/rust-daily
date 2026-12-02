use crate::{ActionError, ActorId, ControllerId, Position, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ObservedActor {
    pub id: ActorId,
    pub position: Position,
    pub health: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub own: ObservedActor,
    pub target: ObservedActor,
}

impl World {
    pub fn observe(
        &self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<Observation, ActionError> {
        todo!("assemble an owned observation from the current actors")
    }
}
