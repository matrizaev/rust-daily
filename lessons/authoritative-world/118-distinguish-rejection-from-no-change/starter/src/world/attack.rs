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
        let [attacker, defender] = self.actors.get_disjoint_mut([&source, &target]);
        let attacker = attacker.ok_or(ActionError::UnknownActor)?;
        let defender = defender.ok_or(ActionError::UnknownActor)?;
        let power = attacker.attack_power;
        let target_health = check_attack(AttackFacts {
            source_alive: attacker.life.is_alive(),
            target_health: defender.life.living_health(),
            source_position: attacker.position,
            target_position: defender.position,
        })?;
        let damage = damage_amount(power, defender.armor);
        defender.life = ActorLife::after_damage(target_health, damage);
        Ok(())
    }
}

fn check_attack(facts: AttackFacts) -> Result<NonZeroU16, ActionError> {
    if !facts.source_alive {
        return Err(ActionError::ActorDefeated);
    }
    let target_health = facts.target_health.ok_or(ActionError::TargetDefeated)?;
    if facts.source_position.distance(facts.target_position) > 1 {
        return Err(ActionError::OutOfRange);
    }
    Ok(target_health)
}

/// Compute nominal damage before clamping at the target's remaining health.
pub fn damage_amount(power: u16, armor: u16) -> u16 {
    power.saturating_sub(armor)
}

use crate::PostHitState;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackOutcome {
    Blocked,
    Applied(AppliedAttack),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppliedAttack {
    source: ActorId,
    target: ActorId,
    damage: NonZeroU16,
    target_state: PostHitState,
}

impl AppliedAttack {
    pub fn source(&self) -> ActorId {
        self.source
    }
    pub fn target(&self) -> ActorId {
        self.target
    }
    pub fn damage(&self) -> NonZeroU16 {
        self.damage
    }
    pub fn target_state(&self) -> PostHitState {
        self.target_state
    }
}
