use super::{AuthorityError, World};
use crate::{ActorId, ControllerId, MovementOutcome, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteRequestError {
    UnknownController,
    NotExternal,
    UnknownActor,
    ActorDefeated,
    AlreadyThere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteApplyError {
    UnknownActor,
    ActorDefeated,
    StaleOrigin,
    StaleLifetime,
    InvalidPath,
}

impl From<AuthorityError> for RouteRequestError {
    fn from(error: AuthorityError) -> Self {
        match error {
            AuthorityError::UnknownController => Self::UnknownController,
            AuthorityError::NotExternal => Self::NotExternal,
        }
    }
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

impl World {
    pub fn create_route_request(
        &self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteRequestError> {
        let id = self.authorize_external_controller(controller)?;
        let actor = self
            .actors
            .get(&id)
            .ok_or(RouteRequestError::UnknownActor)?;
        if !actor.life.is_alive() {
            return Err(RouteRequestError::ActorDefeated);
        }
        if actor.position == destination {
            return Err(RouteRequestError::AlreadyThere);
        }
        Ok(RouteRequest {
            actor: id,
            generation: actor.generation,
            origin: actor.position,
            destination,
        })
    }

    pub fn apply_route(&mut self, result: RouteResult) -> Result<MovementOutcome, RouteApplyError> {
        let actor = self
            .actors
            .get_mut(&result.actor)
            .ok_or(RouteApplyError::UnknownActor)?;
        if !actor.life.is_alive() {
            return Err(RouteApplyError::ActorDefeated);
        }
        if actor.generation != result.generation {
            return Err(RouteApplyError::StaleLifetime);
        }
        if actor.position != result.origin {
            return Err(RouteApplyError::StaleOrigin);
        }
        if !is_valid_route(result.origin, result.destination, &result.waypoints) {
            return Err(RouteApplyError::InvalidPath);
        }
        Ok(actor.relocate(result.actor, result.destination))
    }
}

fn is_valid_route(origin: Position, destination: Position, waypoints: &[Position]) -> bool {
    let mut previous = origin;
    for &point in waypoints {
        if previous == point || (previous.x != point.x && previous.y != point.y) {
            return false;
        }
        previous = point;
    }
    previous == destination
}
