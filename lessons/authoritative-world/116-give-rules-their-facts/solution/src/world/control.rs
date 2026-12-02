use super::{ActionError, World};
use crate::{ActorId, ControlMode, ControllerId, Intent, decide_attack};

impl World {
    pub fn submit(&mut self, controller: ControllerId, intent: Intent) -> Result<(), ActionError> {
        let source = self.external_actor(controller)?;
        self.execute(source, intent)
    }

    pub(super) fn execute(&mut self, source: ActorId, intent: Intent) -> Result<(), ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target),
        }
    }

    pub fn run_autonomous_controller(
        &mut self,
        controller: ControllerId,
    ) -> Result<Option<()>, ActionError> {
        let assignment = self.assignment(controller)?;
        let ControlMode::Autonomous { target } = assignment.mode else {
            return Err(ActionError::NotAutonomous);
        };
        let source = assignment.actor;
        let Some(target) = target else {
            return Ok(None);
        };
        let observation = self.observe(controller, target)?;
        decide_attack(&observation)
            .map(|intent| self.execute(source, intent))
            .transpose()
    }
}
