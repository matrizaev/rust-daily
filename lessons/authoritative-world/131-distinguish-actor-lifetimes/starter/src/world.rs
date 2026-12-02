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
    generation: u64,
    controller: ControllerId,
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
    GenerationExhausted,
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
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(AdmissionError::GenerationExhausted)?;
        slot.insert(Actor {
            generation,
            controller: setup.controller,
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
        self.generation = generation;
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
pub enum RemovalError {
    UnknownActor,
}

impl World {
    pub fn remove(&mut self, id: ActorId) -> Result<(), RemovalError> {
        let actor = self.actors.remove(&id).ok_or(RemovalError::UnknownActor)?;
        self.controllers.remove(&actor.controller);
        for assignment in self.controllers.values_mut() {
            if let ControlMode::Autonomous { target } = &mut assignment.mode
                && *target == Some(id)
            {
                *target = None;
            }
        }
        Ok(())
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

#[cfg(test)]
mod domain_regression {
    use super::*;

    fn setup(id: u32) -> ActorSetup {
        ActorSetup {
            controller: ControllerId(id),
            mode: ControlMode::External,
            health: 20.try_into().unwrap(),
            position: Position { x: 0, y: 0 },
            attack_power: 5,
            armor: 0,
            exposed: false,
            potential_drop: None,
        }
    }

    #[test]
    fn rejected_admissions_never_consume_a_generation_or_install_an_assignment() {
        let mut world = World {
            generation: u64::MAX - 1,
            ..World::default()
        };
        let actor = ActorId(1);
        let fresh = ActorId(2);
        let unknown = ActorId(99);
        assert_eq!(
            world.admit(
                actor,
                ActorSetup {
                    mode: ControlMode::Autonomous {
                        target: Some(unknown)
                    },
                    ..setup(1)
                }
            ),
            Err(AdmissionError::UnknownAutonomousTarget)
        );
        assert_eq!(world.generation, u64::MAX - 1);
        assert_eq!(world.life_of(actor), None);
        assert_eq!(world.actor_for(ControllerId(1)), None);
        world.admit(actor, setup(1)).unwrap();
        assert_eq!(world.actors[&actor].generation, u64::MAX);
        assert_eq!(
            world.admit(actor, setup(2)),
            Err(AdmissionError::ActorAlreadyExists)
        );
        assert_eq!(
            world.admit(fresh, setup(1)),
            Err(AdmissionError::ControllerAlreadyAssigned)
        );
        assert_eq!(
            world.admit(fresh, setup(2)),
            Err(AdmissionError::GenerationExhausted)
        );
        assert_eq!(world.generation, u64::MAX);
        assert_eq!(world.life_of(fresh), None);
        assert_eq!(world.actor_for(ControllerId(1)), Some(actor));
        assert_eq!(world.actor_for(ControllerId(2)), None);
    }

    #[test]
    fn observation_reports_the_missing_participant_instead_of_skipping_the_bot() {
        let mut world = World::default();
        let target = ActorId(1);
        let bot = ActorId(2);
        let controller = ControllerId(2);
        world.admit(target, setup(1)).unwrap();
        world
            .admit(
                bot,
                ActorSetup {
                    mode: ControlMode::Autonomous {
                        target: Some(target),
                    },
                    ..setup(2)
                },
            )
            .unwrap();

        // Public removal clears assignments. Inject an inconsistent registry so
        // the defensive lookup can be checked without weakening that public contract.
        world.actors.remove(&bot).unwrap();
        assert_eq!(
            world.observe(controller, target),
            Err(crate::ObservationError::UnknownActor(bot))
        );
        assert_eq!(
            world.run_autonomous(),
            [AutonomousReport::ObservationRejected {
                controller,
                error: crate::ObservationError::UnknownActor(bot),
            }]
        );
        assert_eq!(world.health(target), Some(20));
    }
}
