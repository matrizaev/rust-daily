use std::num::NonZeroU16;

use super::{ActionError, World};
use crate::combat::LivingTarget;
use crate::combat::RollStream;
use crate::{ActorId, ActorLife, DamageFacts, Position, PostHitState, damage_amount};

struct AttackFacts {
    source_alive: bool,
    target_life: Option<LivingTarget>,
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
        let attacker = attacker.ok_or(ActionError::UnknownActor(source))?;
        let defender = defender.ok_or(ActionError::UnknownActor(target))?;
        let target_life = check_attack(AttackFacts {
            source_alive: attacker.life.is_alive(),
            target_life: defender.life.living_target(),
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
        let cooldown = super::Cooldown::after_attack(now).ok_or(ActionError::ClockOverflow)?;
        let damage = damage_amount(facts, self.rolls.next()).min(target_life.health().get());
        attacker.cooldown = cooldown;
        let Some(damage) = NonZeroU16::new(damage) else {
            return Ok(AttackOutcome::Blocked);
        };
        let life_after = target_life.after_damage(damage);
        let target_state = match life_after {
            ActorLife::Alive { health, .. } => PostHitState::Survived(health),
            ActorLife::Dead { .. } => PostHitState::Defeated,
        };
        defender.life = life_after;
        Ok(AttackOutcome::Applied(AppliedAttack {
            source,
            target,
            damage,
            target_state,
        }))
    }
}

fn check_attack(facts: AttackFacts) -> Result<LivingTarget, ActionError> {
    if !facts.source_alive {
        return Err(ActionError::ActorDefeated);
    }
    let target_life = facts.target_life.ok_or(ActionError::TargetDefeated)?;
    if facts
        .source_position
        .manhattan_distance(facts.target_position)
        > 1
    {
        return Err(ActionError::OutOfRange);
    }
    Ok(target_life)
}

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

impl World {
    pub fn with_roll_seed(seed: u64) -> Self {
        Self {
            rolls: RollStream(seed),
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CombatConsequence(CombatFact);

impl CombatConsequence {
    pub fn fact(self) -> CombatFact {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CombatFact {
    DamageApplied { attack: AppliedAttack },
    Defeated { actor: ActorId },
}

impl AttackOutcome {
    fn damage_consequence(self) -> Option<CombatConsequence> {
        match self {
            Self::Blocked => None,
            Self::Applied(attack) => Some(CombatConsequence(CombatFact::DamageApplied { attack })),
        }
    }
}

impl AttackOutcome {
    fn defeat_consequence(self) -> Option<CombatConsequence> {
        match self {
            Self::Applied(attack) if attack.target_state == PostHitState::Defeated => {
                Some(CombatConsequence(CombatFact::Defeated {
                    actor: attack.target,
                }))
            }
            _ => None,
        }
    }
}

impl AttackOutcome {
    pub fn consequences(self) -> impl Iterator<Item = CombatConsequence> {
        self.damage_consequence()
            .into_iter()
            .chain(self.defeat_consequence())
    }
}
