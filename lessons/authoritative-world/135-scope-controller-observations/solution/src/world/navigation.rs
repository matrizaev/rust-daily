use super::World;
use crate::{ActorId, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    UnknownController,
    UnknownActor,
    ActorDefeated,
    AlreadyThere,
    StaleRevision,
    RevisionExhausted,
    StaleLifetime,
    InvalidPath,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RouteRequest {
    actor: ActorId,
    generation: u64,
    revision: u64,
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
            revision: self.revision,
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
    revision: u64,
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
        &mut self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteError> {
        let id = self
            .actor_for(controller)
            .map_err(|_| RouteError::UnknownController)?;
        let actor = self.actors.get_mut(&id).ok_or(RouteError::UnknownActor)?;
        if actor.health == 0 {
            return Err(RouteError::ActorDefeated);
        }
        if actor.position == destination {
            return Err(RouteError::AlreadyThere);
        }
        let revision = actor
            .bump_route_revision()
            .ok_or(RouteError::RevisionExhausted)?;
        Ok(RouteRequest {
            actor: id,
            generation: actor.generation,
            revision,
            origin: actor.position,
            destination,
        })
    }

    pub fn apply_route(&mut self, result: RouteResult) -> Result<RouteApplied, RouteError> {
        let actor = self
            .actors
            .get_mut(&result.actor)
            .ok_or(RouteError::UnknownActor)?;
        if actor.generation != result.generation {
            return Err(RouteError::StaleLifetime);
        }
        if actor.health == 0 {
            return Err(RouteError::ActorDefeated);
        }
        if actor.route_revision != result.revision {
            return Err(RouteError::StaleRevision);
        }
        if !straight_legs(result.origin, result.destination, &result.waypoints) {
            return Err(RouteError::InvalidPath);
        }
        actor
            .relocate(result.destination)
            .ok_or(RouteError::RevisionExhausted)?;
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
