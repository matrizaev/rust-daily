use std::collections::{HashMap, hash_map::Entry};

use crate::{ActorSetup, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActorId(pub u32);

pub(super) struct Actor {
    pub(super) life: ActorLife,
    attack_power: u16,
    pub(super) position: Position,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor,
    UnknownController,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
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
            life: ActorLife::Alive(setup.health),
            attack_power: setup.attack_power,
            position: setup.position,
        });
        self.controllers.insert(setup.controller, id);
        true
    }

    pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
        self.actor_view(id).map(|actor| actor.life)
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.life_of(id).map(ActorLife::projected_health)
    }

    pub fn player_attack(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(), ActionError> {
        let source = self.actor_for(controller)?;
        self.attack(source, target)
    }

    pub(super) fn actor_view(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        self.controllers
            .get(&controller)
            .copied()
            .ok_or(ActionError::UnknownController)
    }

    pub fn position(&self, id: ActorId) -> Option<Position> {
        self.actor_view(id).map(|actor| actor.position)
    }

    pub fn move_actor(
        &mut self,
        controller: ControllerId,
        position: Position,
    ) -> Result<MovementOutcome, ActionError> {
        let id = self.actor_for(controller)?;
        let actor = self.actors.get_mut(&id).ok_or(ActionError::UnknownActor)?;
        if !actor.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }

        let from = actor.position;
        if position == from {
            return Ok(MovementOutcome::Unchanged { actor: id });
        }
        actor.position = position;
        Ok(MovementOutcome::Moved {
            actor: id,
            from,
            to: position,
        })
    }
}

mod attack;

mod life;
pub use life::ActorLife;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MovementOutcome {
    Unchanged {
        actor: ActorId,
    },
    Moved {
        actor: ActorId,
        from: Position,
        to: Position,
    },
}
