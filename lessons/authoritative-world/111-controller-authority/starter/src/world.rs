use std::collections::{HashMap, hash_map::Entry};
use std::num::NonZeroU16;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ActorId(pub u32);

struct Actor {
    health: NonZeroU16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    ActorAlreadyExists,
}

#[derive(Default)]
pub struct World {
    actors: HashMap<ActorId, Actor>,
}

impl World {
    pub fn admit(&mut self, id: ActorId, initial_health: NonZeroU16) -> Result<(), AdmissionError> {
        let Entry::Vacant(slot) = self.actors.entry(id) else {
            return Err(AdmissionError::ActorAlreadyExists);
        };
        slot.insert(Actor {
            health: initial_health,
        });
        Ok(())
    }

    pub fn health(&self, id: ActorId) -> Option<u16> {
        self.actors.get(&id).map(|actor| actor.health.get())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor(ActorId),
    UnknownController,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
}

mod attack;

mod life;
pub use life::ActorLife;
