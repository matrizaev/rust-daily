use super::{ActionError, World};
use crate::{ActorId, ControllerId, Intent};

impl World {
    pub fn player_attack(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(), ActionError> {
        let source = self.actor_for(controller)?;
        self.attack(source, target)
    }

    pub fn submit(
        &mut self,
        _controller: ControllerId,
        _intent: Intent,
    ) -> Result<(), ActionError> {
        todo!("route both input sources through the authorized attack")
    }
}
