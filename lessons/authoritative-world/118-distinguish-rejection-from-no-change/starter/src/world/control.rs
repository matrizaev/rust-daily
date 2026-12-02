use super::{ActionError, ActionOutcome, World};
use crate::{ControllerId, Intent};

impl World {
    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.actor_for(controller)?;
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => {
                self.move_actor(source, destination)?;
                Ok(ActionOutcome::Moved {
                    actor: source,
                    destination,
                })
            }
        }
    }
}
