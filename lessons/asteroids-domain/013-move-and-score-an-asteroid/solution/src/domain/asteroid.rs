use super::Score;
use crate::{Screen, Vec2};

/// The size class of an asteroid; decides radius, score, and splitting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AsteroidKind {
    Large,
    Medium,
    Small,
}

impl AsteroidKind {
    pub fn radius(self) -> f32 {
        match self {
            Self::Large => 40.0,
            Self::Medium => 22.0,
            Self::Small => 12.0,
        }
    }

    pub fn score(self) -> Score {
        match self {
            Self::Large => Score::new(20),
            Self::Medium => Score::new(50),
            Self::Small => Score::new(100),
        }
    }
}

/// Kinematic state shared by every asteroid, regardless of size.
#[derive(Debug, Clone, Copy)]
struct AsteroidBody {
    position: Vec2,
    velocity: Vec2,
}

/// An asteroid with a size kind and shared kinematic state.
#[derive(Debug, Clone, Copy)]
pub struct Asteroid {
    kind: AsteroidKind,
    body: AsteroidBody,
}

impl Asteroid {
    pub fn new(kind: AsteroidKind, position: Vec2, velocity: Vec2) -> Self {
        Self {
            kind,
            body: AsteroidBody { position, velocity },
        }
    }

    pub fn kind(&self) -> AsteroidKind {
        self.kind
    }

    pub fn position(&self) -> Vec2 {
        self.body.position
    }

    pub fn velocity(&self) -> Vec2 {
        self.body.velocity
    }

    pub fn radius(&self) -> f32 {
        self.kind.radius()
    }

    pub fn score(&self) -> Score {
        self.kind.score()
    }

    /// Integrate motion and wrap around the playfield.
    pub fn update(&mut self, dt: std::time::Duration, screen: Screen) {
        self.body.position += self.body.velocity * dt.as_secs_f32();
        self.body.position = screen.wrap(self.body.position);
    }
}
