use std::num::NonZeroU16;

use crate::{ActorId, ActorLife, ControllerId, Position, World};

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
    pub inventory_items: usize,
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
        let source = self
            .actor_for(controller)
            .ok_or(ObservationError::UnknownController)?;
        let own = self
            .actor_view(source)
            .ok_or(ObservationError::UnknownActor(source))?;
        let seen = self
            .actor_view(target)
            .ok_or(ObservationError::UnknownActor(target))?;
        Ok(Observation {
            own: OwnActor {
                id: source,
                position: own.position,
                inventory_items: own.inventory.len(),
                life: match own.life {
                    ActorLife::Alive { health, .. } => ObservedLife::Alive(health),
                    ActorLife::Dead { .. } => ObservedLife::Dead,
                },
            },
            target: VisibleActor {
                id: target,
                position: seen.position,
                liveness: if seen.life.is_alive() {
                    Liveness::Alive
                } else {
                    Liveness::Dead
                },
            },
        })
    }
}
