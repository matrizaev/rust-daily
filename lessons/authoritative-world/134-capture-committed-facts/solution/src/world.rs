use std::collections::{HashMap, hash_map::Entry};
use std::time::Duration;

use crate::combat::RollStream;
use crate::{ActorId, ActorSetup, ControllerId, Item, Position};

mod attack;
#[cfg(test)]
mod combat_regression;
mod control;
mod loot;
mod navigation;
mod time;

pub use attack::{AttackOutcome, CombatEvent};
pub use control::{ActionError, ActionOutcome, ActionReport, Intent, decide_attack};
pub use loot::{LootCollected, LootError};
pub use navigation::*;
pub use time::{ATTACK_COOLDOWN, ClockOverflow};

use time::Cooldown;

struct Actor {
    generation: u64,
    route_revision: u64,
    controller: ControllerId,
    health: u16,
    position: Position,
    attack_power: u16,
    armor: u16,
    cooldown: Cooldown,
    exposed: bool,
    drop: Option<Item>,
    inventory: Vec<Item>,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: HashMap<ControllerId, ActorId>,
    time: Duration,
    rolls: RollStream,
    autonomous: HashMap<ControllerId, ActorId>,
    generation: u64,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> bool {
        if self.controllers.contains_key(&setup.controller) {
            return false;
        }
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return false;
        };
        let Some(generation) = self.generation.checked_add(1) else {
            return false;
        };
        slot.insert(Actor {
            generation,
            route_revision: 0,
            controller: setup.controller,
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
        self.generation = generation;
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
}

impl World {
    pub fn remove(&mut self, id: ActorId) -> bool {
        let Some(actor) = self.actors.remove(&id) else {
            return false;
        };
        self.controllers.remove(&actor.controller);
        self.autonomous
            .retain(|&controller, target| controller != actor.controller && *target != id);
        true
    }
}

impl Actor {
    fn bump_route_revision(&mut self) -> Option<u64> {
        let next = self.route_revision.checked_add(1)?;
        self.route_revision = next;
        Some(next)
    }

    fn relocate(&mut self, destination: Position) -> Option<()> {
        if self.position != destination {
            self.bump_route_revision()?;
            self.position = destination;
        }
        Some(())
    }
}
