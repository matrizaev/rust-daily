use std::num::NonZeroU16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorLife {
    Alive(NonZeroU16),
    Dead,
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
}

impl LivingTarget {
    pub(crate) fn health(self) -> NonZeroU16 {
        self.health
    }

    pub(crate) fn after_damage(self, damage: NonZeroU16) -> ActorLife {
        NonZeroU16::new(self.health.get().saturating_sub(damage.get()))
            .map_or(ActorLife::Dead, ActorLife::Alive)
    }
}

impl ActorLife {
    pub(crate) fn living_target(self) -> Option<LivingTarget> {
        match self {
            Self::Alive(health) => Some(LivingTarget { health }),
            Self::Dead => None,
        }
    }

    pub fn is_alive(self) -> bool {
        matches!(self, Self::Alive(_))
    }

    /// Numeric health for readers of the compatibility query or client view.
    pub fn projected_health(self) -> u16 {
        match self {
            Self::Alive(health) => health.get(),
            Self::Dead => 0,
        }
    }

    pub(crate) fn post_hit_state(self) -> PostHitState {
        match self {
            Self::Alive(health) => PostHitState::Survived(health),
            Self::Dead => PostHitState::Defeated,
        }
    }
}
