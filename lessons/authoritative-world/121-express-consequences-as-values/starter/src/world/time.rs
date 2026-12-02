use std::time::{Duration, SystemTime, UNIX_EPOCH};

use super::World;

pub const ATTACK_COOLDOWN: Duration = Duration::from_secs(2);

#[derive(Default)]
pub(super) struct Cooldown {
    last_attack: Option<Duration>,
}

impl Cooldown {
    pub(super) fn is_ready(&self, now: Duration) -> bool {
        self.last_attack
            .is_none_or(|last| now.saturating_sub(last) >= ATTACK_COOLDOWN)
    }

    pub(super) fn after_attack(now: Duration) -> Option<Self> {
        now.checked_add(ATTACK_COOLDOWN)?;
        Some(Self {
            last_attack: Some(now),
        })
    }
}

impl World {
    pub fn set_time(&mut self, now: Duration) {
        self.time = Some(now);
    }

    pub fn now(&self) -> Duration {
        self.time.unwrap_or_else(|| {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
        })
    }
}
