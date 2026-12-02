use std::collections::{BTreeMap, HashMap, hash_map::Entry};
use std::time::Duration;

use crate::combat::RollStream;
use crate::{ActorId, ActorLife, ActorSetup, ControlMode, ControllerId, Item, Position};

mod attack;
#[cfg(test)]
mod combat_regression;
mod control;
mod loot;
mod navigation;
mod time;

pub use attack::{AppliedAttack, AttackOutcome, CombatConsequence, CombatFact};
pub use control::{ActionError, ActionOutcome, ActionReport, Intent, decide_attack};
pub use loot::{LootCollected, LootError};
pub use navigation::*;
pub use time::{ATTACK_COOLDOWN, ClockOverflow};

use time::Cooldown;

pub(super) struct Actor {
    generation: u64,
    route_revision: u64,
    controller: ControllerId,
    pub(super) life: ActorLife,
    pub(super) position: Position,
    attack_power: u16,
    armor: u16,
    cooldown: Cooldown,
    exposed: bool,
    pub(super) inventory: Vec<Item>,
}

struct ControllerAssignment {
    actor: ActorId,
    mode: ControlMode,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: BTreeMap<ControllerId, ControllerAssignment>,
    time: Duration,
    rolls: RollStream,
    generation: u64,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> bool {
        if self.controllers.contains_key(&setup.controller) {
            return false;
        }
        if let ControlMode::Autonomous {
            target: Some(target),
        } = setup.mode
            && !self.actors.contains_key(&target)
        {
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
            life: ActorLife::Alive {
                health: setup.health,
                potential_drop: setup.drop,
            },
            position: setup.position,
            attack_power: setup.attack_power,
            armor: setup.armor,
            cooldown: Cooldown::default(),
            exposed: setup.exposed,
            inventory: Vec::new(),
        });
        self.controllers.insert(
            setup.controller,
            ControllerAssignment {
                actor: id,
                mode: setup.mode,
            },
        );
        self.generation = generation;
        true
    }

    pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
        self.actor_view(id).map(|actor| actor.life)
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.life_of(id).map(ActorLife::projected_health)
    }

    pub fn position(&self, id: ActorId) -> Option<Position> {
        self.actor_view(id).map(|actor| actor.position)
    }

    pub(super) fn actor_view(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        self.assignment(controller)
            .map(|assignment| assignment.actor)
    }

    fn assignment(&self, controller: ControllerId) -> Result<&ControllerAssignment, ActionError> {
        self.controllers
            .get(&controller)
            .ok_or(ActionError::UnknownController)
    }

    fn external_actor(&self, controller: ControllerId) -> Result<ActorId, ActionError> {
        let assignment = self.assignment(controller)?;
        match assignment.mode {
            ControlMode::External => Ok(assignment.actor),
            ControlMode::Autonomous { .. } => Err(ActionError::NotExternal),
        }
    }
}

impl World {
    pub fn remove(&mut self, id: ActorId) -> bool {
        let Some(actor) = self.actors.remove(&id) else {
            return false;
        };
        self.controllers.remove(&actor.controller);
        for assignment in self.controllers.values_mut() {
            if let ControlMode::Autonomous { target } = &mut assignment.mode
                && *target == Some(id)
            {
                *target = None;
            }
        }
        true
    }
}

impl Actor {
    fn bump_route_revision(&mut self) -> Option<u64> {
        let next = self.route_revision.checked_add(1)?;
        self.route_revision = next;
        Some(next)
    }

    fn relocate(&mut self, actor: ActorId, to: Position) -> Option<MovementOutcome> {
        let from = self.position;
        if to == from {
            return Some(MovementOutcome::Unchanged { actor });
        }
        self.bump_route_revision()?;
        self.position = to;
        Some(MovementOutcome::Moved { actor, from, to })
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
