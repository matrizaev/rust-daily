use std::collections::{HashMap, hash_map::Entry};

use crate::{ActorSetup, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActorId(pub u32);

struct Actor {
    health: u16,
    attack_power: u16,
    position: Position,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor,
    UnknownController,
    ActorDefeated,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: HashMap<ControllerId, ActorId>,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> bool {
        if self.controllers.contains_key(&setup.controller) {
            return false;
        }
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return false;
        };
        slot.insert(Actor {
            health: setup.health.get(),
            attack_power: setup.attack_power,
            position: setup.position,
        });
        self.controllers.insert(setup.controller, id);
        true
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.actors.get(&id).map(|actor| actor.health)
    }

    pub fn player_attack(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(), ActionError> {
        let source = self.actor_for(controller)?;
        let damage = self
            .actors
            .get(&source)
            .ok_or(ActionError::UnknownActor)?
            .attack_power;
        let target = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor)?;
        target.health = target.health.saturating_sub(damage);
        Ok(())
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        self.controllers
            .get(&controller)
            .copied()
            .ok_or(ActionError::UnknownController)
    }

    pub fn position(&self, id: ActorId) -> Option<Position> {
        self.actors.get(&id).map(|actor| actor.position)
    }

    pub fn move_actor(
        &mut self,
        controller: ControllerId,
        position: Position,
    ) -> Result<(), ActionError> {
        let id = self.actor_for(controller)?;
        let actor = self.actors.get_mut(&id).ok_or(ActionError::UnknownActor)?;
        if actor.health == 0 {
            return Err(ActionError::ActorDefeated);
        }
        actor.position = position;
        Ok(())
    }
}
