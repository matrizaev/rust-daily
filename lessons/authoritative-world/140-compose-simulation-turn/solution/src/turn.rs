use std::time::Duration;

use crate::{
    ActionReport, ActorId, AutonomousReport, ClockOverflow, ControllerId, Intent, LootCollected,
    LootError, MovementOutcome, RouteApplyError, RouteResult, World,
};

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

pub fn run_turn(
    world: &mut World,
    elapsed: Duration,
    routes: impl IntoIterator<Item = RouteResult>,
    inputs: impl IntoIterator<Item = TurnInput>,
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
    let autonomous = world.run_autonomous();
    Ok(TurnReport {
        routes,
        inputs,
        autonomous,
    })
}
