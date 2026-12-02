use super::{AuthorityError, World};
use crate::{ActorId, ControllerId, MovementOutcome, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteRequestError {
    UnknownController,
    NotExternal,
    UnknownActor,
    ActorDefeated,
    AlreadyThere,
    RevisionExhausted,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteApplyError {
    UnknownActor,
    ActorDefeated,
    StaleLifetime,
    StaleRevision,
    InvalidPath,
    RevisionExhausted,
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

impl World {
    pub fn create_route_request(
        &mut self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteRequestError> {
        let id = self.authorize_external_controller(controller)?;
        let actor = self
            .actors
            .get_mut(&id)
            .ok_or(RouteRequestError::UnknownActor)?;
        if !actor.life.is_alive() {
            return Err(RouteRequestError::ActorDefeated);
        }
        if actor.position == destination {
            return Err(RouteRequestError::AlreadyThere);
        }
        let revision = actor
            .bump_route_revision()
            .ok_or(RouteRequestError::RevisionExhausted)?;
        Ok(RouteRequest {
            actor: id,
            generation: actor.generation,
            revision,
            origin: actor.position,
            destination,
        })
    }

    pub fn apply_route(&mut self, result: RouteResult) -> Result<MovementOutcome, RouteApplyError> {
        let actor = self
            .actors
            .get_mut(&result.actor)
            .ok_or(RouteApplyError::UnknownActor)?;
        if actor.generation != result.generation {
            return Err(RouteApplyError::StaleLifetime);
        }
        if !actor.life.is_alive() {
            return Err(RouteApplyError::ActorDefeated);
        }
        if actor.route_revision != result.revision {
            return Err(RouteApplyError::StaleRevision);
        }
        if !is_valid_route(result.origin, result.destination, &result.waypoints) {
            return Err(RouteApplyError::InvalidPath);
        }
        actor
            .relocate(result.actor, result.destination)
            .ok_or(RouteApplyError::RevisionExhausted)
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
