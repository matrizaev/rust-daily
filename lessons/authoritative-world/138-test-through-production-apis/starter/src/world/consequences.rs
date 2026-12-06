use super::{AppliedAttack, AttackOutcome};
use crate::{ActorId, PostHitState};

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
            Self::Applied(attack) if attack.target_state() == PostHitState::Defeated => {
                Some(CombatConsequence(CombatFact::Defeated {
                    actor: attack.target(),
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
