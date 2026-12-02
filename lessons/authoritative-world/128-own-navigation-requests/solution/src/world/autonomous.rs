use std::collections::BTreeMap;
pub(super) use std::collections::btree_map::Entry as AssignmentEntry;

use super::{ActionError, ActionOutcome, ControllerAssignment, World};
use crate::{ActorId, ControlMode, ControllerId, ObservationError, decide_attack};

pub(super) type Assignments = BTreeMap<ControllerId, ControllerAssignment>;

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
        let candidates: Vec<_> = self
            .controllers
            .iter()
            .filter_map(|(&controller, assignment)| match assignment.mode {
                ControlMode::Autonomous {
                    target: Some(target),
                } => Some((controller, target)),
                ControlMode::External | ControlMode::Autonomous { target: None } => None,
            })
            .collect();
        let mut reports = Vec::new();
        for (controller, target) in candidates {
            let observation = match self.observe(controller, target) {
                Ok(observation) => observation,
                Err(error) => {
                    reports.push(AutonomousReport::ObservationRejected { controller, error });
                    continue;
                }
            };
            if let Some(intent) = decide_attack(&observation) {
                reports.push(AutonomousReport::Action(ActionReport {
                    controller,
                    outcome: self.execute_intent(observation.own.id, intent),
                }));
            }
        }
        reports
    }
}
