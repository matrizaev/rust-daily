use std::collections::{HashMap, hash_map::Entry};

use crate::combat::RollStream;
use crate::{ActorId, ActorLife, ActorSetup, ControlMode, ControllerId, Item, Position};
use std::time::Duration;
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
pub enum ActionError {
    UnknownActor(ActorId),
    UnknownController,
    NotExternal,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
    OutOfRange,
    CoolingDown,
    ClockOverflow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AuthorityError {
    UnknownController,
    NotExternal,
}

impl From<AuthorityError> for ActionError {
    fn from(error: AuthorityError) -> Self {
        match error {
            AuthorityError::UnknownController => Self::UnknownController,
            AuthorityError::NotExternal => Self::NotExternal,
        }
    }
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
    controllers: autonomous::Assignments,
    time: Option<Duration>,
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
        let autonomous::AssignmentEntry::Vacant(controller_slot) =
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

mod attack;

pub use attack::{AppliedAttack, AttackOutcome, CombatConsequence, CombatFact};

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

mod autonomous;

pub use autonomous::{ActionReport, AutonomousReport, ControllerConfigurationError};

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
