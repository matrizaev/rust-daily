use crate::Item;

use std::num::NonZeroU16;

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

impl ActorLife {
    pub fn is_alive(self) -> bool {
        matches!(self, Self::Alive { .. })
    }

    pub(crate) fn living_health(self) -> Option<NonZeroU16> {
        match self {
            Self::Alive { health, .. } => Some(health),
            Self::Dead { .. } => None,
        }
    }

    /// Numeric health for readers of the compatibility query or client view.
    pub fn projected_health(self) -> u16 {
        match self {
            Self::Alive { health, .. } => health.get(),
            Self::Dead { .. } => 0,
        }
    }

    pub(crate) fn damaged(self, damage: u16) -> Self {
        match self {
            Self::Alive {
                health,
                potential_drop,
            } => match NonZeroU16::new(health.get().saturating_sub(damage)) {
                Some(health) => Self::Alive {
                    health,
                    potential_drop,
                },
                None => Self::Dead {
                    loot: potential_drop,
                },
            },
            Self::Dead { .. } => self,
        }
    }

    pub(crate) fn post_hit_state(self) -> PostHitState {
        match self.living_health() {
            Some(health) => PostHitState::Survived(health),
            None => PostHitState::Defeated,
        }
    }
}
