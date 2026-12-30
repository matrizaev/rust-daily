use crate::{
    ActionReport, AutonomousReport, ActorId, ControllerId, Intent, LootCollected,
    LootError, MovementOutcome, RouteApplyError, World,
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
    pub fn submit_to(self, world: &mut World) -> InputReport {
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
