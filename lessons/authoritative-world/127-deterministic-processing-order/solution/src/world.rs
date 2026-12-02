use std::collections::{HashMap, hash_map::Entry};

use crate::combat::RollStream;
use crate::{ActorId, ActorSetup, ControllerId, Item, Position};
use std::time::Duration;
use time::Cooldown;

struct Actor {
    health: u16,
    position: Position,
    attack_power: u16,
    armor: u16,
    cooldown: Cooldown,
    exposed: bool,
    drop: Option<Item>,
    inventory: Vec<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor,
    UnknownController,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
    OutOfRange,
    CoolingDown,
    ClockOverflow,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: HashMap<ControllerId, ActorId>,
    time: Option<Duration>,
    rolls: RollStream,
    autonomous: HashMap<ControllerId, ActorId>,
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
            position: setup.position,
            attack_power: setup.attack_power,
            armor: setup.armor,
            cooldown: Cooldown::default(),
            exposed: setup.exposed,
            drop: setup.drop,
            inventory: Vec::new(),
        });
        self.controllers.insert(setup.controller, id);
        true
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.actors.get(&id).map(|actor| actor.health)
    }

    pub fn position(&self, id: ActorId) -> Option<Position> {
        self.actors.get(&id).map(|actor| actor.position)
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        self.controllers
            .get(&controller)
            .copied()
            .ok_or(ActionError::UnknownController)
    }
    fn move_actor(&mut self, id: ActorId, position: Position) -> Result<(), ActionError> {
        let actor = self.actors.get_mut(&id).ok_or(ActionError::UnknownActor)?;
        if actor.health == 0 {
            return Err(ActionError::ActorDefeated);
        }
        actor.position = position;
        Ok(())
    }
}

mod control;

mod attack;

pub use attack::{AttackOutcome, CombatEvent};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Attack(AttackOutcome),
    Moved {
        actor: ActorId,
        destination: Position,
    },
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

mod autonomous;

pub use autonomous::ActionReport;

#[cfg(test)]
mod combat_regression;
