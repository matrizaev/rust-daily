use super::{ActionError, World};
use crate::{ActorId, Position};

struct AttackFacts {
    source_alive: bool,
    target_alive: bool,
    source_position: Position,
    target_position: Position,
}

impl World {
    pub(super) fn attack(&mut self, source: ActorId, target: ActorId) -> Result<(), ActionError> {
        if source == target {
            return Err(ActionError::SelfTarget);
        }
        check_attack(self, source, target)?;
        let power = self
            .actors
            .get(&source)
            .ok_or(ActionError::UnknownActor)?
            .attack_power;
        let defender = self
            .actors
            .get_mut(&target)
            .ok_or(ActionError::UnknownActor)?;
        defender.health = defender
            .health
            .saturating_sub(power.saturating_sub(defender.armor));
        Ok(())
    }
}

fn check_attack(world: &World, source: ActorId, target: ActorId) -> Result<(), ActionError> {
    let attacker = world.actors.get(&source).ok_or(ActionError::UnknownActor)?;
    let defender = world.actors.get(&target).ok_or(ActionError::UnknownActor)?;
    if attacker.health == 0 {
        return Err(ActionError::ActorDefeated);
    }
    if defender.health == 0 {
        return Err(ActionError::TargetDefeated);
    }
    if attacker.position.distance(defender.position) > 1 {
        return Err(ActionError::OutOfRange);
    }
    Ok(())
}
