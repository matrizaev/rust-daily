use crate::{ActorId, Observation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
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
