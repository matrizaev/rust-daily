use super::{AttackOutcome, MovementOutcome, World};
use crate::{ActorId, ControllerId, Liveness, Observation, ObservedLife, Position};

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
        Ok(actor.relocate(id, position))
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
