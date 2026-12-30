use super::{LifeLoss, NonZeroLives, Ship, ShipState};
use crate::Screen;

/// The player: remaining lives, the ship (in whatever state it is in), behind one interface.
#[derive(Debug)]
pub struct Player {
    lives: NonZeroLives,
    ship: ShipState,
}

impl Player {
    /// A fresh player whose ship spawns invulnerable (spawn protection).
    pub fn new(lives: NonZeroLives, screen: Screen) -> Self {
        Self {
            lives,
            ship: ShipState::Invulnerable {
                ship: Ship::spawn(screen),
                remaining: ShipState::INVULNERABILITY_TIME,
            },
        }
    }

    pub fn lives(&self) -> NonZeroLives {
        self.lives
    }

    pub fn ship(&self) -> &ShipState {
        &self.ship
    }

    pub fn update(&mut self, dt: std::time::Duration, screen: Screen) {
        self.ship.update(dt, screen);
    }

    /// The ship was hit. Only an active ship can be hit; invulnerable and
    /// respawning ships are unaffected. Returns `true` when the player has no
    /// lives left — the session is over.
    pub fn hit(&mut self) -> bool {
        if !matches!(self.ship, ShipState::Active(_)) {
            return false;
        }

        match self.lives.lose_one() {
            LifeLoss::Remaining(lives) => {
                self.lives = lives;
                self.ship = ShipState::Respawning {
                    remaining: ShipState::RESPAWN_TIME,
                };
                false
            }
            LifeLoss::GameOver => true,
        }
    }
}
