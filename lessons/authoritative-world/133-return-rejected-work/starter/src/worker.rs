use std::collections::VecDeque;

use crate::{ControllerId, Position, RouteRequest, RouteRequestError, RouteResult, World};

#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError {
    RequestRejected(RouteRequestError),
    WorkerRejected(RouteRequest),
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

pub fn dispatch_route(
    world: &mut World,
    worker: &mut (impl NavigationWorker + ?Sized),
    controller: ControllerId,
    destination: Position,
) -> Result<(), DispatchError> {
    let request = world
        .create_route_request(controller, destination)
        .map_err(DispatchError::RequestRejected)?;
    worker
        .submit(request)
        .map_err(DispatchError::WorkerRejected)
}

#[derive(Default)]
pub struct DeferredNavigator {
    pending: Option<RouteRequest>,
}

impl DeferredNavigator {
    pub fn take_request(&mut self) -> Option<RouteRequest> {
        self.pending.take()
    }
}

impl NavigationWorker for DeferredNavigator {
    fn submit(&mut self, request: RouteRequest) -> Result<(), RouteRequest> {
        if self.pending.is_some() {
            todo!("return the original request without replacing pending work");
        }
        self.pending = Some(request);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerMode {
    Inline,
    Deferred,
}

pub fn select_worker<'a>(
    mode: WorkerMode,
    inline: &'a mut InlineNavigator,
    deferred: &'a mut DeferredNavigator,
) -> &'a mut dyn NavigationWorker {
    match mode {
        WorkerMode::Inline => inline,
        WorkerMode::Deferred => deferred,
    }
}
