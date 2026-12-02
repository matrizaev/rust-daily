#[derive(Debug, Clone, Copy)]
pub struct DamageFacts {
    pub power: u16,
    pub armor: u16,
    pub exposed: bool,
}

/// Compute nominal damage before clamping at the target's remaining health.
pub fn damage_amount(facts: DamageFacts, _roll: AttackRoll) -> u16 {
    let after_armor = facts.power.saturating_sub(facts.armor);
    if facts.exposed {
        after_armor.saturating_add(after_armor / 2)
    } else {
        after_armor
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackRoll {
    Normal,
    Critical,
}
