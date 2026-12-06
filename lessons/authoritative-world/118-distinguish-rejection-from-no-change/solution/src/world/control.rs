use super::{ActionError, ActionOutcome, World};
use crate::{ActorId, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
    Move { destination: Position },
}

impl World {
    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self
            .actor_for(controller)
            .ok_or(ActionError::UnknownController)?;
        self.execute_intent(source, intent)
    }

    fn execute_intent(
        &mut self,
        source: ActorId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => self
                .move_actor(source, destination)
                .map(ActionOutcome::Movement),
        }
    }
}
