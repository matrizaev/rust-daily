use super::{AttackOutcome, AuthorityError, MovementOutcome, World};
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
        Ok(actor.relocate(id, destination))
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
