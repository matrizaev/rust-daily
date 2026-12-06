use std::collections::BTreeMap;
use std::time::Duration;

use crate::{
    ActionError, ActionOutcome, ActorId, ClockOverflow, ControllerId, Intent, Liveness,
    LootCollected, LootError, MovementOutcome, Observation, ObservationError, ObservedLife,
    RouteApplyError, RouteResult, World,
};

pub fn run_turn(
    world: &mut World,
    elapsed: Duration,
    routes: impl IntoIterator<Item = RouteResult>,
    inputs: impl IntoIterator<Item = TurnInput>,
    roster: &BTreeMap<ControllerId, ActorId>,
) -> Result<TurnReport, ClockOverflow> {
    world.advance(elapsed)?;
    let routes = routes
        .into_iter()
        .map(|result| world.apply_route(result))
        .collect();
    let inputs = inputs
        .into_iter()
        .map(|input| input.submit_to(world))
        .collect();
    let autonomous = run_autonomous_pass(world, roster);
    Ok(TurnReport {
        routes,
        inputs,
        autonomous,
    })
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnInput {
    Intent {
        controller: ControllerId,
        intent: Intent,
    },
    Loot {
        controller: ControllerId,
        defeated: ActorId,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub enum InputReport {
    Action(ActionReport),
    Loot {
        controller: ControllerId,
        outcome: Result<LootCollected, LootError>,
    },
}

#[derive(Debug, PartialEq, Eq)]
pub struct TurnReport {
    pub routes: Vec<Result<MovementOutcome, RouteApplyError>>,
    pub inputs: Vec<InputReport>,
    pub autonomous: Vec<AutonomousReport>,
}

impl TurnInput {
    fn submit_to(self, world: &mut World) -> InputReport {
        match self {
            Self::Intent { controller, intent } => InputReport::Action(ActionReport {
                controller,
                outcome: world.submit(controller, intent),
            }),
            Self::Loot {
                controller,
                defeated,
            } => InputReport::Loot {
                controller,
                outcome: world.collect_loot(controller, defeated),
            },
        }
    }
}
