use super::{ActionError, World};
use crate::{ActorId, ControllerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
}

impl World {
    pub fn submit(
        &mut self,
        _controller: ControllerId,
        _intent: Intent,
    ) -> Result<(), ActionError> {
        todo!("resolve the controller and dispatch its intent")
    }

    fn execute_intent(&mut self, _source: ActorId, _intent: Intent) -> Result<(), ActionError> {
        todo!("dispatch the intent for the resolved actor")
    }
}
