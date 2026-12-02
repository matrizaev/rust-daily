use super::{ActionError, World};
use crate::ActorId;

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        let damage = self
            .actors
            .get(&source)
            .ok_or(ActionError::UnknownActor)?
            .attack_power();
        let target = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor)?;
        target.health = target.health.saturating_sub(damage);
        Ok(())
    }
}
