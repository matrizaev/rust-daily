use std::collections::{HashMap, hash_map::Entry};

use crate::{ActorSetup, ControllerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActorId(pub u32);

struct Actor {
    life: ActorLife,
    attack_power: u16,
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
        });
        self.controllers.insert(setup.controller, id);
        true
    }

    pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
        self.actors.get(&id).map(|actor| actor.life)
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

    pub(super) fn actor_for(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        self.controllers
            .get(&controller)
            .copied()
            .ok_or(ActionError::UnknownController)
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
