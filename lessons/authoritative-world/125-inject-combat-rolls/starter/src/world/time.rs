use std::time::Duration;

use super::World;

pub const ATTACK_COOLDOWN: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Cooldown {
    ready_at: Duration,
}

impl Cooldown {
    pub(super) fn is_ready(&self, now: Duration) -> bool {
        now >= self.ready_at
    }

    pub(super) fn after_attack(now: Duration) -> Option<Self> {
        let ready_at = now.checked_add(ATTACK_COOLDOWN)?;
        Some(Self { ready_at })
    }
}

impl World {
    pub fn advance(&mut self, elapsed: Duration) -> Result<(), ClockOverflow> {
        let next = self.now().checked_add(elapsed).ok_or(ClockOverflow)?;
        self.time = Some(next);
        Ok(())
    }

    pub fn now(&self) -> Duration {
        self.time.unwrap_or_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockOverflow;
