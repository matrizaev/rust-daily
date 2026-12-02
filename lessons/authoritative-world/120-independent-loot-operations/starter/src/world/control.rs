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

#[derive(Debug, PartialEq, Eq)]
pub enum AttackAndCollectError {
    Attack(ActionError),
    Loot(LootError),
}

impl World {
    pub fn attack_and_collect(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(ActionOutcome, LootCollected), AttackAndCollectError> {
        let source = self
            .actor_for(controller)
            .map_err(AttackAndCollectError::Attack)?;
        let attack = self
            .submit(controller, Intent::Attack { target })
            .map_err(AttackAndCollectError::Attack)?;
        let loot = self
            .claim_loot(source, target)
            .map_err(AttackAndCollectError::Loot)?;
        Ok((attack, loot))
    }
}
