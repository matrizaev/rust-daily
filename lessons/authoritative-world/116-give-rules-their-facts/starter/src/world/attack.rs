use std::num::NonZeroU16;

use super::life::LivingTarget;
use super::{ActionError, World};
use crate::{ActorId, Position};

struct AttackFacts {
    source_alive: bool,
    target_life: Option<LivingTarget>,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let target_life = check_attack(self, source, target)?;
        let power = self
            .actors
            .get(&source)
            .ok_or(ActionError::UnknownActor(source))?
            .attack_power;
        let defender = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor(target))?;
        let damage = power.saturating_sub(defender.armor);
        if let Some(damage) = NonZeroU16::new(damage.min(target_life.health().get())) {
            defender.life = target_life.after_damage(damage);
        }
        Ok(())
    }
}

fn check_attack(
    world: &World,
    source: ActorId,
    target: ActorId,
) -> Result<LivingTarget, ActionError> {
    let attacker = world
        .actors
        .get(&source)
        .ok_or(ActionError::UnknownActor(source))?;
    let defender = world
        .actors
        .get(&target)
        .ok_or(ActionError::UnknownActor(target))?;
    if !attacker.life.is_alive() {
        return Err(ActionError::ActorDefeated);
    }
    let target_life = defender
        .life
        .living_target()
        .ok_or(ActionError::TargetDefeated)?;
    if attacker.position.manhattan_distance(defender.position) > 1 {
        return Err(ActionError::OutOfRange);
    }
    Ok(target_life)
}
