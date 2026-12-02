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
        let source = self.actor_for(controller)?;
        Ok(Observation {
            own: self.observed(source)?,
            target: self.observed(target)?,
        })
    }

    fn observed(&self, id: ActorId) -> Result<ObservedActor, ActionError> {
        let health = self.health(id).ok_or(ActionError::UnknownActor)?;
        let position = self.position(id).ok_or(ActionError::UnknownActor)?;
        Ok(ObservedActor {
            id,
            position,
            health,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OwnActor {
    pub id: ActorId,
    pub position: Position,
    pub health: u16,
    pub inventory_items: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VisibleActor {
    pub id: ActorId,
    pub position: Position,
    pub alive: bool,
}
