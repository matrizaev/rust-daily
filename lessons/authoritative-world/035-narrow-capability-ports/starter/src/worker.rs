use std::collections::VecDeque;

use crate::{ControllerId, Position, RouteRequest, RouteRequestError, RouteResult, World};

#[derive(Default)]
pub struct InlineNavigator {
    completed: VecDeque<RouteResult>,
}

impl InlineNavigator {
    pub fn take_result(&mut self) -> Option<RouteResult> {
        self.completed.pop_front()
    }

    pub fn submit(&mut self, request: RouteRequest) {
        let from = request.origin();
        let to = request.destination();
        let mut waypoints = Vec::new();
        if from.x != to.x && from.y != to.y {
            waypoints.push(Position { x: to.x, y: from.y });
        }
        waypoints.push(to);
        self.completed.push_back(request.finish(waypoints));
    }
}

pub fn dispatch_route(
    world: &World,
    worker: &mut InlineNavigator,
    controller: ControllerId,
    destination: Position,
) -> Result<(), RouteRequestError> {
    let request = world.create_route_request(controller, destination)?;
    worker.submit(request);
    Ok(())
}
