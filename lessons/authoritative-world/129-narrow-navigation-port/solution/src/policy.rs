use std::collections::BTreeMap;

use crate::{
    ActionError, ActionOutcome, ActorId, ControllerId, Intent, Liveness, Observation,
    ObservationError, ObservedLife, World,
};

pub fn decide_attack(observation: &Observation) -> Option<Intent> {
    let own = observation.own;
    let target = observation.target;
    (matches!(own.life, ObservedLife::Alive(_))
        && target.liveness == Liveness::Alive
        && own.id != target.id
        && own.position.manhattan_distance(target.position) <= 1)
        .then_some(Intent::Attack { target: target.id })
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

/// Run the host's current targets in controller-ID order.
pub fn run_autonomous_pass(
    world: &mut World,
    roster: &BTreeMap<ControllerId, ActorId>,
) -> Vec<AutonomousReport> {
    let mut reports = Vec::new();
    for (&controller, &target) in roster {
        let observation = match world.observe(controller, target) {
            Ok(observation) => observation,
            Err(error) => {
                reports.push(AutonomousReport::ObservationRejected { controller, error });
                continue;
            }
        };
        if let Some(intent) = decide_attack(&observation) {
            reports.push(AutonomousReport::Action(ActionReport {
                controller,
                outcome: world.submit(controller, intent),
            }));
        }
    }
    reports
}
