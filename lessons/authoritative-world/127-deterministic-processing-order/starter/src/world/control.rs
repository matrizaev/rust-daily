use super::{ActionError, ActionOutcome, LootCollected, LootError, World};
use crate::{ActorId, ControllerId, Intent};

impl World {
    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.external_actor(controller)?;
        self.execute(source, intent)
    }

    pub(super) fn execute(
        &mut self,
        source: ActorId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => self
                .move_actor(source, destination)
                .map(ActionOutcome::Movement),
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
            .external_actor(controller)
            .map_err(LootError::from_authority)?;
        self.claim_loot(collector, defeated)
    }
}
