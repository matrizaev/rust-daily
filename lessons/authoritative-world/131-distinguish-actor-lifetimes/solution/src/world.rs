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
    generation: u64,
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
}
