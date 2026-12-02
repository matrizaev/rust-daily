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
pub use control::{
    ActionError, ActionOutcome, ActionReport, AutonomousReport, ControllerConfigurationError,
    Intent, decide_attack,
};
pub use loot::{LootCollected, LootError};
pub use navigation::*;
pub use time::{ATTACK_COOLDOWN, ClockOverflow};

use time::Cooldown;

pub(super) struct Actor {
    pub(super) life: ActorLife,
    pub(super) position: Position,
    attack_power: u16,
    armor: u16,
    cooldown: Cooldown,
    exposed: bool,
    pub(super) inventory: Vec<Item>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthorityError {
    UnknownController,
    NotExternal,
}

struct ControllerAssignment {
    actor: ActorId,
    mode: ControlMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    ActorAlreadyExists,
    ControllerAlreadyAssigned,
    UnknownAutonomousTarget,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: BTreeMap<ControllerId, ControllerAssignment>,
    time: Duration,
    rolls: RollStream,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> Result<(), AdmissionError> {
        if let ControlMode::Autonomous {
            target: Some(target),
        } = setup.mode
            && !self.actors.contains_key(&target)
        {
            return Err(AdmissionError::UnknownAutonomousTarget);
        }
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return Err(AdmissionError::ActorAlreadyExists);
        };
        let std::collections::btree_map::Entry::Vacant(controller_slot) =
            self.controllers.entry(setup.controller)
        else {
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
        controller_slot.insert(ControllerAssignment {
            actor: id,
            mode: setup.mode,
        });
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

    pub(super) fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }

    pub(super) fn actor_for(&self, controller: ControllerId) -> Option<ActorId> {
        self.assignment(controller)
            .map(|assignment| assignment.actor)
    }

    fn assignment(&self, controller: ControllerId) -> Option<&ControllerAssignment> {
        self.controllers.get(&controller)
    }

    fn authorize_external_controller(
        &self,
        controller: ControllerId,
    ) -> Result<ActorId, AuthorityError> {
        let assignment = self
            .assignment(controller)
            .ok_or(AuthorityError::UnknownController)?;
        match assignment.mode {
            ControlMode::External => Ok(assignment.actor),
            ControlMode::Autonomous { .. } => Err(AuthorityError::NotExternal),
        }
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
