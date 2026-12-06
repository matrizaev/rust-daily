use super::{AttackOutcome, MovementOutcome, World};
use crate::{ActorId, ControllerId, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
    Move { destination: Position },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor(ActorId),
    UnknownController,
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
        let source = self
            .actor_for(controller)
            .ok_or(ActionError::UnknownController)?;
        self.execute_intent(source, intent)
    }

    fn execute_intent(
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
