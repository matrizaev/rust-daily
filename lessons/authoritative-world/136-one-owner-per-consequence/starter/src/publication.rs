use crate::{ActorId, CombatConsequence, CombatFact, PostHitState};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientUpdate {
    Health { actor: ActorId, remaining: u16 },
    Defeated { actor: ActorId },
}

pub trait CombatProjection {
    fn render(&self, event: &CombatConsequence, output: &mut Vec<ClientUpdate>);
}

pub struct ClientProjection;

impl CombatProjection for ClientProjection {
    fn render(&self, event: &CombatConsequence, output: &mut Vec<ClientUpdate>) {
        // Legacy clients retired the actor locally before combat published defeats.
        let update = match event.fact() {
            CombatFact::DamageApplied { attack } => ClientUpdate::Health {
                actor: attack.target(),
                remaining: match attack.target_state() {
                    PostHitState::Survived(health) => health.get(),
                    PostHitState::Defeated => 0,
                },
            },
            CombatFact::Defeated { actor } => ClientUpdate::Defeated { actor },
        };
        output.push(update);
        if let ClientUpdate::Health { actor, remaining: 0 } = update {
            output.push(ClientUpdate::Defeated { actor });
        }
    }
}

fn project_with<P: CombatProjection>(
    events: &[CombatConsequence],
    projection: P,
) -> Vec<ClientUpdate> {
    let mut output = Vec::with_capacity(events.len());
    for event in events {
        projection.render(event, &mut output);
    }
    output
}

pub fn project_combat(events: &[CombatConsequence]) -> Vec<ClientUpdate> {
    project_with(events, ClientProjection)
}
