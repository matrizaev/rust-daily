use super::{ActionError, World};
use crate::{ActorId, ActorLife};

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let [attacker, defender] = self.actors.get_disjoint_mut([&source, &target]);
        let attacker = attacker.ok_or(ActionError::UnknownActor)?;
        let defender = defender.ok_or(ActionError::UnknownActor)?;
        if !attacker.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }
        let ActorLife::Alive(health) = defender.life else {
            return Err(ActionError::TargetDefeated);
        };
        defender.life = ActorLife::after_damage(health, attacker.attack_power);
        Ok(())
    }
}
