use std::collections::BTreeMap;

use super::{ActionError, ActionOutcome, ControllerAssignment, World};
use crate::{ActorId, ControlMode, ControllerId, decide_attack};

pub(super) type Assignments = BTreeMap<ControllerId, ControllerAssignment>;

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
        let candidates: Vec<_> = self
            .controllers
            .iter()
            .filter_map(|(&controller, assignment)| match assignment.mode {
                ControlMode::Autonomous {
                    target: Some(target),
                } => Some((controller, assignment.actor, target)),
                _ => None,
            })
            .collect();
        let mut reports = Vec::new();
        for (controller, source, target) in candidates {
            let Ok(observation) = self.observe(controller, target) else {
                continue;
            };
            if let Some(intent) = decide_attack(&observation) {
                reports.push(ActionReport {
                    controller,
                    outcome: self.execute(source, intent),
                });
            }
        }
        reports
    }
}
