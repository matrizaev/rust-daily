use std::num::NonZeroU16;

use super::{ActionError, World};
use crate::{ActorId, ActorLife};

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let [attacker, defender] = self.actors.get_disjoint_mut([&source, &target]);
        let attacker = attacker.ok_or(ActionError::UnknownActor(source))?;
        let defender = defender.ok_or(ActionError::UnknownActor(target))?;
        if !attacker.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }
        let ActorLife::Alive(health) = defender.life else {
            return Err(ActionError::TargetDefeated);
        };
        if let Some(damage) = NonZeroU16::new(attacker.attack_power.min(health.get())) {
            defender.life = ActorLife::after_damage(health, damage);
        }
        Ok(())
    }
}
