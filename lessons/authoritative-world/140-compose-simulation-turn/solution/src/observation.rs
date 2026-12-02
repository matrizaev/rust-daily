use crate::{ActionError, ActorId, ControllerId, Position, World};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Observation {
    pub own: OwnActor,
    pub target: VisibleActor,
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

impl World {
    pub fn observe(
        &self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<Observation, ActionError> {
        let source = self.actor_for(controller)?;
        let own = OwnActor {
            id: source,
            position: self.position(source).ok_or(ActionError::UnknownActor)?,
            health: self.health(source).ok_or(ActionError::UnknownActor)?,
            inventory_items: self
                .inventory(source)
                .ok_or(ActionError::UnknownActor)?
                .len(),
        };
        let target = VisibleActor {
            id: target,
            position: self.position(target).ok_or(ActionError::UnknownActor)?,
            alive: self.health(target).ok_or(ActionError::UnknownActor)? != 0,
        };
        Ok(Observation { own, target })
    }
}
