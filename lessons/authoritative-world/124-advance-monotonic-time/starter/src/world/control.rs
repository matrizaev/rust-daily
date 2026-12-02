use super::{ActionError, ActionOutcome, LootCollected, LootError, World};
use crate::{ActorId, ControllerId, Intent};

impl World {
    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.actor_for(controller)?;
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => {
                self.move_actor(source, destination)?;
                Ok(ActionOutcome::Moved {
                    actor: source,
                    destination,
                })
            }
        }
    }
}

impl World {
    pub fn collect_loot(
        &mut self,
        controller: ControllerId,
        defeated: ActorId,
    ) -> Result<LootCollected, LootError> {
        let collector = self
            .actor_for(controller)
            .map_err(|_| LootError::UnknownController)?;
        self.claim_loot(collector, defeated)
    }
}
