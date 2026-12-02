use crate::{ActorId, Observation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Attack { target: ActorId },
}

pub fn decide_attack(_observation: &Observation) -> Option<Intent> {
    None
}
