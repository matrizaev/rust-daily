use std::collections::VecDeque;

use crate::{ControllerId, Position, RouteRequest, RouteRequestError, RouteResult, World};

#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError {
    Route(RouteRequestError),
    Busy(RouteRequest),
}

#[derive(Default)]
pub struct InlineNavigator {
    completed: VecDeque<RouteResult>,
}

impl InlineNavigator {
    pub fn take_result(&mut self) -> Option<RouteResult> {
        self.completed.pop_front()
    }
}

pub trait NavigationWorker {
    fn submit(&mut self, request: RouteRequest) -> Result<(), RouteRequest>;
}

impl NavigationWorker for InlineNavigator {
    fn submit(&mut self, request: RouteRequest) -> Result<(), RouteRequest> {
        let from = request.origin();
        let to = request.destination();
        let mut waypoints = Vec::new();
        if from.x != to.x && from.y != to.y {
            waypoints.push(Position { x: to.x, y: from.y });
        }
        waypoints.push(to);
        self.completed.push_back(request.finish(waypoints));
        Ok(())
    }
}

pub fn queue_route(
    world: &World,
    worker: &mut impl NavigationWorker,
    controller: ControllerId,
    destination: Position,
) -> Result<(), DispatchError> {
    let request = world
        .request_route(controller, destination)
        .map_err(DispatchError::Route)?;
    worker.submit(request).map_err(DispatchError::Busy)
}
