use super::{ActionError, ActionOutcome, World};
use crate::{ActorId, ControllerId, decide_attack};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActionReport {
    pub controller: ControllerId,
    pub outcome: Result<ActionOutcome, ActionError>,
}

impl World {
    pub fn set_autonomous_target(
        &mut self,
        controller: ControllerId,
        target: ActorId,
    ) -> Result<(), ActionError> {
        self.actor_for(controller)?;
        self.autonomous.insert(controller, target);
        Ok(())
    }

    pub fn run_autonomous(&mut self) -> Vec<ActionReport> {
        let mut candidates: Vec<_> = self
            .autonomous
            .iter()
            .map(|(&controller, &target)| (controller, target))
            .collect();
        candidates.sort_unstable_by_key(|&(controller, _)| controller);
        let mut reports = Vec::new();
        for (controller, target) in candidates {
            let Ok(observation) = self.observe(controller, target) else {
                continue;
            };
            if let Some(intent) = decide_attack(&observation) {
                reports.push(ActionReport {
                    controller,
                    outcome: self.submit(controller, intent),
                });
            }
        }
        reports
    }
}
