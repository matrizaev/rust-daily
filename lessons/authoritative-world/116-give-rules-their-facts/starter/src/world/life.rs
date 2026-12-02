use std::num::NonZeroU16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActorLife {
    Alive(NonZeroU16),
    Dead,
}

impl ActorLife {
    pub fn is_alive(self) -> bool {
        matches!(self, Self::Alive(_))
    }

    pub(crate) fn living_health(self) -> Option<NonZeroU16> {
        match self {
            Self::Alive(health) => Some(health),
            Self::Dead => None,
        }
    }

    /// Numeric health for readers of the compatibility query or client view.
    pub fn projected_health(self) -> u16 {
        match self {
            Self::Alive(health) => health.get(),
            Self::Dead => 0,
        }
    }

    pub(crate) fn after_damage(health: NonZeroU16, damage: u16) -> Self {
        NonZeroU16::new(health.get().saturating_sub(damage)).map_or(Self::Dead, Self::Alive)
    }
}
