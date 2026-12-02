use super::{AttackOutcome, MovementOutcome, World};
use crate::{ActorId, ControlMode, ControllerId, Liveness, Observation, ObservedLife, Position};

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
        && own.position.distance(target.position) <= 1)
        .then_some(Intent::Attack { target: target.id })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor,
    UnknownController,
    NotExternal,
    NotAutonomous,
    ActorDefeated,
    TargetDefeated,
    SelfTarget,
    OutOfRange,
    CoolingDown,
    ClockOverflow,
    RevisionExhausted,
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
        position: Position,
    ) -> Result<MovementOutcome, ActionError> {
        let actor = self.actors.get_mut(&id).ok_or(ActionError::UnknownActor)?;
        if !actor.life.is_alive() {
            return Err(ActionError::ActorDefeated);
        }
        actor
            .relocate(id, position)
            .ok_or(ActionError::RevisionExhausted)
    }

    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.external_actor(controller)?;
        self.execute(source, intent)
    }

    pub(super) fn execute(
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
