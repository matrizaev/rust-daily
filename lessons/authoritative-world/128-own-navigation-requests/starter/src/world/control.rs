use super::{AttackOutcome, World};
use crate::{ActorId, ControllerId, Observation, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
    Move { destination: Position },
}

pub fn decide_attack(observation: &Observation) -> Option<Intent> {
    let own = observation.own;
    let target = observation.target;
    (own.health != 0
        && target.health != 0
        && own.id != target.id
        && own.position.distance(target.position) <= 1)
        .then_some(Intent::Attack { target: target.id })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActionError {
    UnknownActor,
    UnknownController,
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
    Moved {
        actor: ActorId,
        destination: Position,
    },
}

impl World {
    fn move_actor(&mut self, id: ActorId, position: Position) -> Result<(), ActionError> {
        let actor = self.actors.get_mut(&id).ok_or(ActionError::UnknownActor)?;
        if actor.health == 0 {
            return Err(ActionError::ActorDefeated);
        }
        actor.position = position;
        Ok(())
    }

    pub fn submit(
        &mut self,
        controller: ControllerId,
        intent: Intent,
    ) -> Result<ActionOutcome, ActionError> {
        let source = self.actor_for(controller)?;
        match intent {
            Intent::Attack { target } => self.attack(source, target).map(ActionOutcome::Attack),
            Intent::Move { destination } => {
                self.move_actor(source, destination)?;
                Ok(ActionOutcome::Moved {
                    actor: source,
                    destination,
                })
            }
        }
    }
}
