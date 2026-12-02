use super::{ActionError, World};
use crate::combat::RollStream;
use crate::{ActorId, DamageFacts, Position, damage_amount};

struct AttackFacts {
    source_alive: bool,
    target_alive: bool,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub(super) fn attack(
        &mut self,
        source: ActorId,
        target: ActorId,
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
        let power = attacker.attack_power;
        let facts = DamageFacts {
            power,
            armor: defender.armor,
            exposed: defender.exposed,
        };
        let mut staged_rolls = self.rolls;
        let damage = damage_amount(facts, staged_rolls.next()).min(defender.health);
        let cooldown = super::Cooldown::after_attack(now).ok_or(ActionError::ClockOverflow)?;
        attacker.cooldown = cooldown;
        self.rolls = staged_rolls;
        if damage == 0 {
            return Ok(AttackOutcome::Blocked);
        }
        defender.health -= damage;
        let mut events = Vec::with_capacity(if defender.health == 0 { 2 } else { 1 });
        if defender.health == 0 {
            events.push(CombatEvent::Defeated { actor: target });
        }
        events.push(CombatEvent::DamageApplied {
            source,
            target,
            damage,
            remaining_health: defender.health,
        });
        Ok(AttackOutcome::Applied(events))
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttackOutcome {
    Blocked,
    Applied(Vec<CombatEvent>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatEvent {
    Defeated {
        actor: ActorId,
    },
    DamageApplied {
        source: ActorId,
        target: ActorId,
        damage: u16,
        remaining_health: u16,
    },
}

impl World {
    pub fn with_roll_seed(seed: u64) -> Self {
        Self {
            rolls: RollStream(seed),
            ..Self::default()
        }
    }
}
