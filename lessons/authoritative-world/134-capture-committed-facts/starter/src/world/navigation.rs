use super::{ActionError, World};
use crate::{ActorId, ControllerId, MovementOutcome, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    UnknownController,
    NotExternal,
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

impl World {
    pub fn request_route(
        &mut self,
        controller: ControllerId,
        destination: Position,
    ) -> Result<RouteRequest, RouteError> {
        let id = self
            .external_actor(controller)
            .map_err(|error| match error {
                ActionError::NotExternal => RouteError::NotExternal,
                _ => RouteError::UnknownController,
            })?;
        let actor = self.actors.get_mut(&id).ok_or(RouteError::UnknownActor)?;
        if !actor.life.is_alive() {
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

    pub fn apply_route(&mut self, result: RouteResult) -> Result<MovementOutcome, RouteError> {
        let actor = self
            .actors
            .get_mut(&result.actor)
            .ok_or(RouteError::UnknownActor)?;
        if actor.generation != result.generation {
            return Err(RouteError::StaleLifetime);
        }
        if !actor.life.is_alive() {
            return Err(RouteError::ActorDefeated);
        }
        if actor.route_revision != result.revision {
            return Err(RouteError::StaleRevision);
        }
        if !straight_legs(result.origin, result.destination, &result.waypoints) {
            return Err(RouteError::InvalidPath);
        }
        actor
            .relocate(result.actor, result.destination)
            .ok_or(RouteError::RevisionExhausted)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ActorSetup, ControlMode, Intent};

    #[test]
    fn exhausted_revision_rejects_actual_movement_without_changing_position_or_revision() {
        let id = ActorId(1);
        let controller = ControllerId(1);
        let from = Position { x: 0, y: 0 };
        let mut world = World::default();
        assert!(world.admit(
            id,
            ActorSetup {
                controller,
                mode: ControlMode::External,
                position: from,
                health: 10.try_into().unwrap(),
                attack_power: 2,
                armor: 0,
                exposed: false,
                drop: None,
            }
        ));
        world.actors.get_mut(&id).unwrap().route_revision = u64::MAX;
        assert_eq!(
            world.submit(
                controller,
                Intent::Move {
                    destination: Position { x: 1, y: 0 }
                }
            ),
            Err(ActionError::RevisionExhausted)
        );
        assert_eq!(world.position(id), Some(from));
        assert_eq!(world.actors[&id].route_revision, u64::MAX);
    }
}
