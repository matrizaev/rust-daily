use std::collections::{HashMap, hash_map::Entry};
use std::time::Duration;

use crate::combat::RollStream;
use crate::{ActorId, ActorLife, ActorSetup, ControllerId, Item, Position};

mod attack;
#[cfg(test)]
mod combat_regression;
mod consequences;
mod control;
mod observation;
pub use observation::*;
mod loot;
mod navigation;
mod time;

pub use attack::{AppliedAttack, AttackOutcome};
pub use consequences::{CombatConsequence, CombatFact};
pub use control::{ActionError, ActionOutcome, Intent};
pub use loot::{LootCollected, LootError};
pub use navigation::*;
pub use time::{ATTACK_COOLDOWN, ClockOverflow};

use time::Cooldown;

struct Actor {
    life: ActorLife,
    position: Position,
    attack_power: u16,
    armor: u16,
    cooldown: Cooldown,
    exposed: bool,
    inventory: Vec<Item>,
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
    time: Duration,
    rolls: RollStream,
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
            life: ActorLife::Alive {
                health: setup.health,
                potential_drop: setup.potential_drop,
            },
            position: setup.position,
            attack_power: setup.attack_power,
            armor: setup.armor,
            cooldown: Cooldown::default(),
            exposed: setup.exposed,
            inventory: Vec::new(),
        });
        controller_slot.insert(id);
        Ok(())
    }

    pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
        self.actor(id).map(|actor| actor.life)
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.life_of(id).map(ActorLife::projected_health)
    }

    pub fn position(&self, id: ActorId) -> Option<Position> {
        self.actor(id).map(|actor| actor.position)
    }

    fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }

    fn actor_for(&self, controller: ControllerId) -> Option<ActorId> {
        self.controllers.get(&controller).copied()
    }
}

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

impl Actor {
    fn relocate(&mut self, actor: ActorId, to: Position) -> MovementOutcome {
        let from = self.position;
        if to == from {
            return MovementOutcome::Unchanged { actor };
        }
        self.position = to;
        MovementOutcome::Moved { actor, from, to }
    }
}
