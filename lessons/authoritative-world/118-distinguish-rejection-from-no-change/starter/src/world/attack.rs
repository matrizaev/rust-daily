use super::{ActionError, World};
use crate::{ActorId, Position};

struct AttackFacts {
    source_alive: bool,
    target_alive: bool,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let attacker = self.actors.get(&source).ok_or(ActionError::UnknownActor)?;
        let source_alive = attacker.health != 0;
        let source_position = attacker.position;
        let power = attacker.attack_power;
        let defender = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor)?;
        check_attack(AttackFacts {
            source_alive,
            target_alive: defender.health != 0,
            source_position,
            target_position: defender.position,
        })?;
        let damage = damage_amount(power, defender.armor);
        defender.health = defender.health.saturating_sub(damage);
        Ok(())
    }
}

fn check_attack(facts: AttackFacts) -> Result<(), ActionError> {
    if !facts.source_alive {
        return Err(ActionError::ActorDefeated);
    }
    if !facts.target_alive {
        return Err(ActionError::TargetDefeated);
    }
    if facts.source_position.distance(facts.target_position) > 1 {
        return Err(ActionError::OutOfRange);
    }
    Ok(())
}

/// Compute nominal damage before clamping at the target's remaining health.
pub fn damage_amount(power: u16, armor: u16) -> u16 {
    power.saturating_sub(armor)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttackOutcome {
    Blocked,
    Damage { damage: u16 },
}
