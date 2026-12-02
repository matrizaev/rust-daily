use super::{ActionError, World};
use crate::{ActorId, ControlMode, ControllerId, Intent, ObservationError, decide_attack};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AutonomousControllerError {
    UnknownController,
    NotAutonomous,
    Observation(ObservationError),
    Execution(ActionError),
}

impl World {
    pub fn submit(&mut self, controller: ControllerId, intent: Intent) -> Result<(), ActionError> {
        let source = self.authorize_external_controller(controller)?;
        self.execute_intent(source, intent)
    }

    pub(super) fn execute_intent(
        &mut self,
        source: ActorId,
        intent: Intent,
    ) -> Result<(), ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target),
        }
    }

    pub fn run_autonomous_controller(
        &mut self,
        controller: ControllerId,
    ) -> Result<Option<()>, AutonomousControllerError> {
        let assignment = self
            .assignment(controller)
            .ok_or(AutonomousControllerError::UnknownController)?;
        let ControlMode::Autonomous { target } = assignment.mode else {
            return Err(AutonomousControllerError::NotAutonomous);
        };
        let source = assignment.actor;
        let Some(target) = target else {
            return Ok(None);
        };
        let observation = self
            .observe(controller, target)
            .map_err(AutonomousControllerError::Observation)?;
        decide_attack(&observation)
            .map(|intent| self.execute_intent(source, intent))
            .transpose()
            .map_err(AutonomousControllerError::Execution)
    }
}
