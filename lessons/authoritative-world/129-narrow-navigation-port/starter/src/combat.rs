use std::num::NonZeroU16;

use crate::Item;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorLife {
    Alive {
        health: NonZeroU16,
        potential_drop: Option<Item>,
    },
    Dead {
        loot: Option<Item>,
    },
}

/// Historical state following an applied attack; it contains no loot data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PostHitState {
    Survived(NonZeroU16),
    Defeated,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct LivingTarget {
    health: NonZeroU16,
    potential_drop: Option<Item>,
}

impl LivingTarget {
    pub(crate) fn health(self) -> NonZeroU16 {
        self.health
    }

    pub(crate) fn after_damage(self, damage: NonZeroU16) -> ActorLife {
        let Self {
            health,
            potential_drop,
        } = self;
        match NonZeroU16::new(health.get().saturating_sub(damage.get())) {
            Some(health) => ActorLife::Alive {
                health,
                potential_drop,
            },
            None => ActorLife::Dead {
                loot: potential_drop,
            },
        }
    }
}

impl ActorLife {
    pub(crate) fn living_target(self) -> Option<LivingTarget> {
        match self {
            Self::Alive {
                health,
                potential_drop,
            } => Some(LivingTarget {
                health,
                potential_drop,
            }),
            Self::Dead { .. } => None,
        }
    }

    pub fn is_alive(self) -> bool {
        matches!(self, Self::Alive { .. })
    }

    /// Numeric health for readers of the compatibility query or client view.
    pub fn projected_health(self) -> u16 {
        match self {
            Self::Alive { health, .. } => health.get(),
            Self::Dead { .. } => 0,
        }
    }

    pub(crate) fn post_hit_state(self) -> PostHitState {
        match self {
            Self::Alive { health, .. } => PostHitState::Survived(health),
            Self::Dead { .. } => PostHitState::Defeated,
        }
    }
}

#[derive(Default)]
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
