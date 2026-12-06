use super::{AppliedAttack, AttackOutcome};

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
}

impl AttackOutcome {
    pub fn damage_consequence(self) -> Option<CombatConsequence> {
        todo!("derive a damage fact from the committed outcome")
    }
}
