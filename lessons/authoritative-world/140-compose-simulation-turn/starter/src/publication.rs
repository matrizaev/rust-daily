use crate::{ActorId, CombatConsequence, CombatFact, PostHitState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientUpdate {
    Health { actor: ActorId, remaining: u16 },
    Defeated { actor: ActorId },
}

pub fn project_combat(events: &[CombatConsequence]) -> Vec<ClientUpdate> {
    events
        .iter()
        .map(|event| match event.fact() {
            CombatFact::DamageApplied { attack } => ClientUpdate::Health {
                actor: attack.target(),
                remaining: match attack.target_state() {
                    PostHitState::Survived(health) => health.get(),
                    PostHitState::Defeated => 0,
                },
            },
            CombatFact::Defeated { actor } => ClientUpdate::Defeated { actor },
        })
        .collect()
}
