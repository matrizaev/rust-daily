use std::collections::HashMap;

use super::{ActionError, ActionOutcome, ControllerAssignment, World};
use crate::{ActorId, ControlMode, ControllerId};

pub(super) type Assignments = HashMap<ControllerId, ControllerAssignment>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionReport {
    pub controller: ControllerId,
    pub outcome: Result<ActionOutcome, ActionError>,
}

impl World {
    pub fn set_autonomous_target(
        &mut self,
        controller: ControllerId,
        target: Option<ActorId>,
    ) -> Result<(), ActionError> {
        let assignment = self
            .controllers
            .get_mut(&controller)
            .ok_or(ActionError::UnknownController)?;
        let ControlMode::Autonomous { target: configured } = &mut assignment.mode else {
            return Err(ActionError::NotAutonomous);
        };
        if let Some(id) = target
            && !self.actors.contains_key(&id)
        {
            return Err(ActionError::UnknownActor);
        }
        *configured = target;
        Ok(())
    }

    pub fn run_autonomous(&mut self) -> Vec<ActionReport> {
        todo!("run one ordered pass over the autonomous targets")
    }
}
