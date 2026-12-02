use crate::{ActorId, CombatEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientUpdate {
    Health { actor: ActorId, remaining: u16 },
    Defeated { actor: ActorId },
}

pub fn project_combat(events: &[CombatEvent]) -> Vec<ClientUpdate> {
    events
        .iter()
        .map(|event| match *event {
            CombatEvent::DamageApplied {
                target,
                remaining_health,
                ..
            } => ClientUpdate::Health {
                actor: target,
                remaining: remaining_health,
            },
            CombatEvent::Defeated { actor } => ClientUpdate::Defeated { actor },
        })
        .collect()
}
