#[derive(Debug, Clone, Copy)]
pub struct DamageFacts {
    pub power: u16,
    pub armor: u16,
    pub exposed: bool,
}

/// Compute nominal damage before clamping at the target's remaining health.
pub fn damage_amount(facts: DamageFacts, roll: AttackRoll) -> u16 {
    let after_armor = facts.power.saturating_sub(facts.armor);
    let modified = if facts.exposed {
        after_armor.saturating_add(after_armor / 2)
    } else {
        after_armor
    };
    match roll {
        AttackRoll::Normal => modified,
        AttackRoll::Critical => modified.saturating_mul(2),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackRoll {
    Normal,
    Critical,
}

#[derive(Default, Clone, Copy)]
pub(crate) struct RollStream(pub(crate) u64);

impl RollStream {
    // Fixed generator for reproducible gameplay; not for security-sensitive randomness.
    pub(crate) fn next(&mut self) -> AttackRoll {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        if self.0 >> 62 == 3 {
            AttackRoll::Critical
        } else {
            AttackRoll::Normal
        }
    }
}
