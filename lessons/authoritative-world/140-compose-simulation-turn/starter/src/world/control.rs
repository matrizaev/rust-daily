use super::{AttackOutcome, AuthorityError, MovementOutcome, World};
use crate::{
    ActorId, ControlMode, ControllerId, Liveness, Observation, ObservationError, ObservedLife,
    Position,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
    Move { destination: Position },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor(ActorId),
    UnknownController,
    NotExternal,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
    OutOfRange,
    CoolingDown,
    ClockOverflow,
    RevisionExhausted,
}

impl From<AuthorityError> for ActionError {
    fn from(error: AuthorityError) -> Self {
        match error {
            AuthorityError::UnknownController => Self::UnknownController,
            AuthorityError::NotExternal => Self::NotExternal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActionOutcome {
    Attack(AttackOutcome),
    Movement(MovementOutcome),
}

impl World {
    fn move_actor(
        &mut self,
        id: ActorId,
        destination: Position,
    ) -> Result<MovementOutcome, ActionError> {
        let actor = self
            .actors
            .get_mut(&id)
            .ok_or(ActionError::UnknownActor(id))?;
        if !actor.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }
        actor
            .relocate(id, destination)
            .ok_or(ActionError::RevisionExhausted)
    }

    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.authorize_external_controller(controller)?;
        self.execute_intent(source, intent)
    }

    pub(super) fn execute_intent(
        &mut self,
        source: ActorId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => self
                .move_actor(source, destination)
                .map(ActionOutcome::Movement),
        }
    }
}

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
