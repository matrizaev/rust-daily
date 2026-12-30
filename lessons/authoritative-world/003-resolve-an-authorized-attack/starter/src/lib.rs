use std::num::NonZeroU16;

mod world {
    use std::collections::{HashMap, hash_map::Entry};

    use crate::{ActorSetup, ControllerId};

    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
    pub struct ActorId(pub u32);

    struct Actor {
        life: ActorLife,
        attack_power: u16,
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
                life: ActorLife::Alive(setup.health),
                attack_power: setup.attack_power,
            });
            controller_slot.insert(id);
            Ok(())
        }

        pub fn life_of(&self, id: ActorId) -> Option<ActorLife> {
            self.actors.get(&id).map(|actor| actor.life)
        }

        pub fn health(&self, id: ActorId) -> Option<u16> {
            self.life_of(id).map(ActorLife::projected_health)
        }

    }

    pub use life::ActorLife;

    mod life {
        use std::num::NonZeroU16;

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum ActorLife {
            Alive(NonZeroU16),
            Dead,
        }

        impl ActorLife {
            pub fn is_alive(self) -> bool {
                matches!(self, Self::Alive(_))
            }

            /// Numeric health for readers of the compatibility query or client view.
            pub fn projected_health(self) -> u16 {
                match self {
                    Self::Alive(health) => health.get(),
                    Self::Dead => 0,
                }
            }
        }
    }
}
pub use world::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ControllerId(pub u32);

#[derive(Debug, Clone, Copy)]
pub struct ActorSetup {
    pub controller: ControllerId,
    pub health: NonZeroU16,
    pub attack_power: u16,
}
