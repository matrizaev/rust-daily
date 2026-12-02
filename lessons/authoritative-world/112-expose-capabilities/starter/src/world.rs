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
    UnknownActor(ActorId),
    UnknownController,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    ActorAlreadyExists,
    ControllerAlreadyAssigned,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: HashMap<ControllerId, ActorId>,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> Result<(), AdmissionError> {
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return Err(AdmissionError::ActorAlreadyExists);
        };
        let Entry::Vacant(controller_slot) = self.controllers.entry(setup.controller) else {
            return Err(AdmissionError::ControllerAlreadyAssigned);
        };
        slot.insert(Actor {
            life: ActorLife::Alive(setup.health),
            attack_power: setup.attack_power,
        });
        controller_slot.insert(id);
        Ok(())
    }

    pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
        self.actors.get(&id).map(|actor| actor.life)
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.life_of(id).map(ActorLife::projected_health)
    }

    pub fn submit_attack(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(), ActionError> {
        let source = self
            .actor_for(controller)
            .ok_or(ActionError::UnknownController)?;
        self.attack(source, target)
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Option<ActorId> {
        self.controllers.get(&controller).copied()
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
