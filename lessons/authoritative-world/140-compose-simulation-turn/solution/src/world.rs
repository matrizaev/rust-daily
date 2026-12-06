use std::collections::{HashMap, hash_map::Entry};
use std::time::Duration;

use crate::combat::RollStream;
use crate::{ActorId, ActorLife, ActorSetup, ControllerId, Item, Position};

mod attack;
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
    generation: u64,
    route_revision: u64,
    controller: ControllerId,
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
    GenerationExhausted,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
    controllers: HashMap<ControllerId, ActorId>,
    time: Duration,
    rolls: RollStream,
    generation: u64,
}

impl World {
    pub fn admit(&mut self, id: ActorId, setup: ActorSetup) -> Result<(), AdmissionError> {
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return Err(AdmissionError::ActorAlreadyExists);
        };
        let Entry::Vacant(controller_slot) = self.controllers.entry(setup.controller) else {
            return Err(AdmissionError::ControllerAlreadyAssigned);
        };
        let generation = self
            .generation
            .checked_add(1)
            .ok_or(AdmissionError::GenerationExhausted)?;
        slot.insert(Actor {
            generation,
            route_revision: 0,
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
        controller_slot.insert(id);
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

    fn actor(&self, id: ActorId) -> Option<&Actor> {
        self.actors.get(&id)
    }

    fn actor_for(&self, controller: ControllerId) -> Option<ActorId> {
        self.controllers.get(&controller).copied()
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
        Ok(())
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

#[cfg(test)]
mod domain_regression {
    use super::*;

    fn setup(id: u32) -> ActorSetup {
        ActorSetup {
            controller: ControllerId(id),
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
            generation: u64::MAX - 2,
            ..World::default()
        };
        let actor = ActorId(1);
        let fresh = ActorId(2);
        world.admit(actor, setup(1)).unwrap();
        assert_eq!(world.actors[&actor].generation, u64::MAX - 1);
        assert_eq!(
            world.admit(actor, setup(2)),
            Err(AdmissionError::ActorAlreadyExists)
        );
        assert_eq!(
            world.admit(fresh, setup(1)),
            Err(AdmissionError::ControllerAlreadyAssigned)
        );
        assert_eq!(world.generation, u64::MAX - 1);
        assert_eq!(world.life_of(fresh), None);
        assert_eq!(world.actor_for(ControllerId(1)), Some(actor));
        assert_eq!(world.actor_for(ControllerId(2)), None);
        world.admit(fresh, setup(2)).unwrap();
        assert_eq!(world.actors[&fresh].generation, u64::MAX);
        assert_eq!(
            world.admit(ActorId(3), setup(3)),
            Err(AdmissionError::GenerationExhausted)
        );
        assert_eq!(world.generation, u64::MAX);
        assert_eq!(world.life_of(ActorId(3)), None);
        assert_eq!(world.actor_for(ControllerId(3)), None);
    }

    #[test]
    fn exhausted_revision_rejects_request_apply_and_move_without_mutating_the_actor() {
        let id = ActorId(1);
        let controller = ControllerId(1);
        let from = Position { x: 0, y: 0 };
        let mut world = World::default();
        world.admit(id, setup(1)).unwrap();
        let destination = Position { x: 1, y: 0 };
        world.actors.get_mut(&id).unwrap().route_revision = u64::MAX - 1;
        let result = world
            .create_route_request(controller, destination)
            .unwrap()
            .finish(vec![destination]);
        assert_eq!(
            world.create_route_request(controller, destination),
            Err(RouteRequestError::RevisionExhausted)
        );
        assert_eq!(
            world.apply_route(result),
            Err(RouteApplyError::RevisionExhausted)
        );
        assert_eq!(
            world.submit(
                controller,
                crate::Intent::Move {
                    destination: Position { x: 1, y: 0 }
                }
            ),
            Err(ActionError::RevisionExhausted)
        );
        assert_eq!(world.position(id), Some(from));
        assert_eq!(world.actors[&id].route_revision, u64::MAX);
    }
}

#[cfg(test)]
mod combat_regression {
    use std::num::NonZeroU16;
    use std::time::Duration;

    use crate::{
        ATTACK_COOLDOWN, ActionError, ActorId, ActorSetup, ControllerId, Intent, Position, World,
    };

    #[test]
    fn a_second_attack_waits_for_the_first_attacks_cooldown() {
        let mut world = World::default();
        let attacker = ActorId(1);
        let target = ActorId(2);
        let controller = ControllerId(1);
        for (id, controller) in [(attacker, controller), (target, ControllerId(2))] {
            world
                .admit(
                    id,
                    ActorSetup {
                        controller,
                        position: Position { x: 0, y: 0 },
                        health: NonZeroU16::new(100).unwrap(),
                        attack_power: 20,
                        armor: 0,
                        exposed: false,
                        potential_drop: None,
                    },
                )
                .unwrap();
        }
        let attack = Intent::Attack { target };
        assert!(world.submit(controller, attack).is_ok());
        assert_eq!(world.health(target), Some(80));
        assert_eq!(
            world.submit(controller, attack),
            Err(ActionError::CoolingDown)
        );
        assert_eq!(world.health(target), Some(80));
        world
            .advance(ATTACK_COOLDOWN - Duration::from_nanos(1))
            .unwrap();
        assert_eq!(
            world.submit(controller, attack),
            Err(ActionError::CoolingDown)
        );
        world.advance(Duration::from_nanos(1)).unwrap();
        assert!(world.submit(controller, attack).is_ok());
        assert_eq!(world.health(target), Some(60));
    }

    #[test]
    fn rejected_preparation_preserves_installed_random_state() {
        let mut world = World::with_roll_seed(8);
        for id in [1, 2] {
            world
                .admit(
                    ActorId(id),
                    ActorSetup {
                        controller: ControllerId(id),
                        position: Position { x: 0, y: 0 },
                        health: NonZeroU16::new(100).unwrap(),
                        attack_power: 20,
                        armor: 0,
                        exposed: false,
                        potential_drop: None,
                    },
                )
                .unwrap();
        }
        world.advance(Duration::MAX).unwrap();
        let before = world.rolls.0;
        let intent = Intent::Attack { target: ActorId(2) };
        assert_eq!(
            world.submit(ControllerId(1), intent),
            Err(ActionError::ClockOverflow)
        );
        assert_eq!(world.health(ActorId(2)), Some(100));
        assert_eq!(world.rolls.0, before);
    }
}
