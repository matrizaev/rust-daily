use super::{ActionError, World};
use crate::{ActorId, ControllerId, Position};

struct AttackFacts {
    source_alive: bool,
    target_alive: bool,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub fn attack_with_listener(
        &mut self,
        controller: ControllerId,
        target: ActorId,
        notify: impl FnOnce(DamageNotice),
    ) -> Result<AttackOutcome, ActionError> {
        let source = self.actor_for(controller)?;
        self.attack_notifying(source, target, notify)
    }

    pub(super) fn attack(
        &mut self,
        source: ActorId,
        target: ActorId,
    ) -> Result<AttackOutcome, ActionError> {
        self.attack_notifying(source, target, |_| {})
    }

    fn attack_notifying(
        &mut self,
        source: ActorId,
        target: ActorId,
        notify: impl FnOnce(DamageNotice),
    ) -> Result<AttackOutcome, ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        let now = self.now();
        let [attacker, defender] = self.actors.get_disjoint_mut([&source, &target]);
        let attacker = attacker.ok_or(ActionError::UnknownActor)?;
        let defender = defender.ok_or(ActionError::UnknownActor)?;
        check_attack(AttackFacts {
            source_alive: attacker.health != 0,
            target_alive: defender.health != 0,
            source_position: attacker.position,
            target_position: defender.position,
        })?;
        if !attacker.cooldown.is_ready(now) {
            return Err(ActionError::CoolingDown);
        }
        attacker.cooldown = super::Cooldown::after_attack(now).ok_or(ActionError::ClockOverflow)?;
        let power = attacker.attack_power;
        let facts = DamageFacts {
            power,
            armor: defender.armor,
            exposed: defender.exposed,
        };
        let damage = damage_amount(facts).min(defender.health);
        if damage == 0 {
            return Ok(AttackOutcome::Blocked);
        }
        defender.health -= damage;
        notify(DamageNotice {
            source,
            target,
            damage,
        });
        Ok(AttackOutcome::Damage { damage })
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
pub fn damage_amount(facts: DamageFacts) -> u16 {
    let after_armor = facts.power.saturating_sub(facts.armor);
    if facts.exposed {
        after_armor.saturating_add(after_armor / 2)
    } else {
        after_armor
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttackOutcome {
    Blocked,
    Damage { damage: u16 },
}

#[derive(Debug, Clone, Copy)]
pub struct DamageFacts {
    pub power: u16,
    pub armor: u16,
    pub exposed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatEvent {
    DamageApplied {
        source: ActorId,
        target: ActorId,
        damage: u16,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DamageNotice {
    pub source: ActorId,
    pub target: ActorId,
    pub damage: u16,
}
