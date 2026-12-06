use std::collections::{HashMap, hash_map::Entry};

use crate::combat::RollStream;
use crate::{ActorId, ActorLife, ActorSetup, ControllerId, Item, Position};
use std::time::Duration;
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
pub enum ActionError {
    UnknownActor(ActorId),
    UnknownController,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
    OutOfRange,
    CoolingDown,
    ClockOverflow,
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
    time: Option<Duration>,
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

    fn move_actor(
        &mut self,
        id: ActorId,
        destination: Position,
    ) -> Result<MovementOutcome, ActionError> {
        let actor = self
            .actors
            .get_mut(&id)
            .ok_or(ActionError::UnknownActor(id))?;
        if !actor.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }

        let from = actor.position;
        if destination == from {
            return Ok(MovementOutcome::Unchanged { actor: id });
        }
        actor.position = destination;
        Ok(MovementOutcome::Moved {
            actor: id,
            from,
            to: destination,
        })
    }
}

mod control;
pub use control::Intent;
mod observation;
pub use observation::*;

mod attack;
mod consequences;

pub use attack::{AppliedAttack, AttackOutcome};
pub use consequences::{CombatConsequence, CombatFact};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Attack(AttackOutcome),
    Movement(MovementOutcome),
}

mod loot;

pub use loot::{LootCollected, LootError};

mod time;

pub use time::{ATTACK_COOLDOWN, ClockOverflow};

impl World {
    pub fn with_roll_seed(seed: u64) -> Self {
        Self {
            rolls: RollStream(seed),
            ..Self::default()
        }
    }
}

#[cfg(test)]
mod combat_regression;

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
