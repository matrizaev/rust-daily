use super::{ActionError, World};
use crate::{ActorId, AttackOutcome, ControllerId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
}

impl World {
    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<AttackOutcome, ActionError> {
        let source = self
            .actor_for(controller)
            .ok_or(ActionError::UnknownController)?;
        self.execute_intent(source, intent)
    }

    fn execute_intent(
        &mut self,
        source: ActorId,
        intent: Intent,
    ) -> Result<AttackOutcome, ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target),
        }
    }
}
