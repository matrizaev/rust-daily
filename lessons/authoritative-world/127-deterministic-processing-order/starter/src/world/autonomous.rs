use std::collections::HashMap;
pub(super) use std::collections::hash_map::Entry as AssignmentEntry;

use super::{ActionError, ActionOutcome, ControllerAssignment, World};
use crate::{ActorId, ControlMode, ControllerId, ObservationError};

pub(super) type Assignments = HashMap<ControllerId, ControllerAssignment>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControllerConfigurationError {
    UnknownController,
    NotAutonomous,
    UnknownTarget,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionReport {
    pub controller: ControllerId,
    pub outcome: Result<ActionOutcome, ActionError>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutonomousReport {
    Action(ActionReport),
    ObservationRejected {
        controller: ControllerId,
        error: ObservationError,
    },
}

impl World {
    pub fn set_autonomous_target(
        &mut self,
        controller: ControllerId,
        target: Option<ActorId>,
    ) -> Result<(), ControllerConfigurationError> {
        let assignment = self
            .controllers
            .get_mut(&controller)
            .ok_or(ControllerConfigurationError::UnknownController)?;
        let ControlMode::Autonomous { target: configured } = &mut assignment.mode else {
            return Err(ControllerConfigurationError::NotAutonomous);
        };
        if let Some(id) = target
            && !self.actors.contains_key(&id)
        {
            return Err(ControllerConfigurationError::UnknownTarget);
        }
        *configured = target;
        Ok(())
    }

    pub fn run_autonomous(&mut self) -> Vec<AutonomousReport> {
        todo!("run one ordered pass over the autonomous targets")
    }
}
