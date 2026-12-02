use super::{ActionError, World};
use crate::{ControllerId, Intent};

impl World {
    pub fn submit(&mut self, controller: ControllerId, intent: Intent) -> Result<(), ActionError> {
        let source = self.actor_for(controller)?;
        match intent {
            Intent::Attack { target } => self.attack(source, target),
        }
    }
}
