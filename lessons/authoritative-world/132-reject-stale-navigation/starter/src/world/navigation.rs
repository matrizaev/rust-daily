use super::World;
use crate::{ActorId, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    UnknownController,
    UnknownActor,
    ActorDefeated,
    AlreadyThere,
    StaleOrigin,
    StaleLifetime,
    InvalidPath,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RouteRequest {
    actor: ActorId,
    generation: u64,
    origin: Position,
    destination: Position,
}

impl RouteRequest {
    pub fn actor(&self) -> ActorId {
        self.actor
    }
    pub fn origin(&self) -> Position {
        self.origin
    }
    pub fn destination(&self) -> Position {
        self.destination
    }

    pub fn finish(self, waypoints: Vec<Position>) -> RouteResult {
        RouteResult {
            actor: self.actor,
            generation: self.generation,
            origin: self.origin,
            destination: self.destination,
            waypoints,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct RouteResult {
    actor: ActorId,
    generation: u64,
    origin: Position,
    destination: Position,
    waypoints: Vec<Position>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RouteApplied {
    pub actor: ActorId,
    pub destination: Position,
}

impl World {
    pub fn request_route(
        &self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteError> {
        let id = self
            .actor_for(controller)
            .map_err(|_| RouteError::UnknownController)?;
        let actor = self.actors.get(&id).ok_or(RouteError::UnknownActor)?;
        if actor.health == 0 {
            return Err(RouteError::ActorDefeated);
        }
        if actor.position == destination {
            return Err(RouteError::AlreadyThere);
        }
        Ok(RouteRequest {
            actor: id,
            generation: actor.generation,
            origin: actor.position,
            destination,
        })
    }

    pub fn apply_route(&mut self, result: RouteResult) -> Result<RouteApplied, RouteError> {
        let actor = self
            .actors
            .get_mut(&result.actor)
            .ok_or(RouteError::UnknownActor)?;
        if actor.health == 0 {
            return Err(RouteError::ActorDefeated);
        }
        if actor.generation != result.generation {
            return Err(RouteError::StaleLifetime);
        }
        if actor.position != result.origin {
            return Err(RouteError::StaleOrigin);
        }
        if !straight_legs(result.origin, result.destination, &result.waypoints) {
            return Err(RouteError::InvalidPath);
        }
        actor.position = result.destination;
        Ok(RouteApplied {
            actor: result.actor,
            destination: result.destination,
        })
    }
}

fn straight_legs(origin: Position, destination: Position, waypoints: &[Position]) -> bool {
    let mut previous = origin;
    for &point in waypoints {
        if previous == point || (previous.x != point.x && previous.y != point.y) {
            return false;
        }
        previous = point;
    }
    previous == destination
}
