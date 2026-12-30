use super::Ship;
use crate::{Screen, Vec2};

/// The ship pose needed to create a bullet, without coupling Weapon to Ship.
#[derive(Debug, Clone, Copy)]
pub struct FiringPose {
    origin: Vec2,
    direction: Vec2,
}

impl From<&Ship> for FiringPose {
    fn from(ship: &Ship) -> Self {
        Self {
            origin: ship.position(),
            direction: Vec2::new(ship.heading().sin(), -ship.heading().cos()),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WeaponConfig {
    cooldown: std::time::Duration,
    muzzle_offset: f32,
    bullet_speed: f32,
    bullet_lifetime: std::time::Duration,
}

impl WeaponConfig {
    pub const fn new(
        cooldown: std::time::Duration,
        muzzle_offset: f32,
        bullet_speed: f32,
        bullet_lifetime: std::time::Duration,
    ) -> Self {
        Self {
            cooldown,
            muzzle_offset,
            bullet_speed,
            bullet_lifetime,
        }
    }

    pub fn bullet(&self, pose: FiringPose) -> Bullet {
        Bullet::new(
            pose.origin + pose.direction * self.muzzle_offset,
            pose.direction * self.bullet_speed,
            self.bullet_lifetime,
        )
    }
}

/// A bullet in flight. Dies when its lifetime expires or it leaves the screen
/// (bullets do not wrap).
#[derive(Debug, Clone, Copy)]
pub struct Bullet {
    position: Vec2,
    velocity: Vec2,
    remaining: std::time::Duration,
}

impl Bullet {
    pub fn new(position: Vec2, velocity: Vec2, remaining: std::time::Duration) -> Self {
        Self {
            position,
            velocity,
            remaining,
        }
    }

    pub fn position(&self) -> Vec2 {
        self.position
    }

    /// Advance one frame; returns false when the bullet should be removed
    /// (lifetime expired or off-screen).
    pub fn update(&mut self, dt: std::time::Duration, screen: Screen) -> bool {
        self.position += self.velocity * dt.as_secs_f32();
        self.remaining = self.remaining.saturating_sub(dt);
        !self.remaining.is_zero() && screen.contains(self.position)
    }
}
