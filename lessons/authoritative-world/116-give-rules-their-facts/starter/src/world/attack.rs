use std::num::NonZeroU16;

use super::{ActionError, World};
use crate::{ActorId, ActorLife, Position};

struct AttackFacts {
    source_alive: bool,
    target_health: Option<NonZeroU16>,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let target_health = check_attack(self, source, target)?;
        let power = self
            .actors
            .get(&source)
            .ok_or(ActionError::UnknownActor)?
            .attack_power;
        let defender = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor)?;
        let damage = power.saturating_sub(defender.armor);
        defender.life = ActorLife::after_damage(target_health, damage);
        Ok(())
    }
}

fn check_attack(
    world: &World,
    source: ActorId,
    target: ActorId,
) -> Result<NonZeroU16, ActionError> {
    let attacker = world.actors.get(&source).ok_or(ActionError::UnknownActor)?;
    let defender = world.actors.get(&target).ok_or(ActionError::UnknownActor)?;
    if !attacker.life.is_alive() {
        return Err(ActionError::ActorDefeated);
    }
    let ActorLife::Alive(target_health) = defender.life else {
        return Err(ActionError::TargetDefeated);
    };
    if attacker.position.distance(defender.position) > 1 {
        return Err(ActionError::OutOfRange);
    }
    Ok(target_health)
}
