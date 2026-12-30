use super::{
    Asteroid, Bullet, NonZeroLives, Player, Score, Wave,
};
use crate::{Screen};

/// How a frame of play ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayOutcome {
    /// The session continues.
    Continued,
    /// The player lost their last ship; `score` is the final score.
    PlayerKilled(Score),
}

/// A live session: the player, every asteroid and bullet in flight, and the
/// session counters.
#[derive(Debug)]
pub struct PlayingGame {
    screen: Screen,
    player: Player,
    asteroids: Vec<Asteroid>,
    bullets: Vec<Bullet>,
    score: Score,
    wave: Wave,
}

impl PlayingGame {
    pub fn new(screen: Screen) -> Self {
        Self {
            screen,
            player: Player::new(
                NonZeroLives::new(3).expect("three lives is non-zero"),
                screen,
            ),
            asteroids: Vec::new(),
            bullets: Vec::new(),
            score: Score::ZERO,
            wave: Wave::FIRST,
        }
    }

    pub fn lives(&self) -> NonZeroLives {
        self.player.lives()
    }

    pub fn asteroids(&self) -> &[Asteroid] {
        &self.asteroids
    }

    pub fn bullets(&self) -> &[Bullet] {
        &self.bullets
    }

    pub fn score(&self) -> Score {
        self.score
    }

    pub fn wave(&self) -> Wave {
        self.wave
    }
}
