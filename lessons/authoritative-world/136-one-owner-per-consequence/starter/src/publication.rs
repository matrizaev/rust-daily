use crate::{ActorId, CombatEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientUpdate {
    Health { actor: ActorId, remaining: u16 },
    Defeated { actor: ActorId },
}

pub trait CombatProjection {
    fn render(&self, event: &CombatEvent, output: &mut Vec<ClientUpdate>);
}

pub struct ClientProjection;

impl CombatProjection for ClientProjection {
    fn render(&self, event: &CombatEvent, output: &mut Vec<ClientUpdate>) {
        match *event {
            CombatEvent::Defeated { actor } => output.push(ClientUpdate::Defeated { actor }),
            CombatEvent::DamageApplied {
                target,
                remaining_health,
                ..
            } => {
                output.push(ClientUpdate::Health {
                    actor: target,
                    remaining: remaining_health,
                });
                if remaining_health == 0 {
                    output.push(ClientUpdate::Defeated { actor: target });
                }
            }
        }
    }
}

fn project_with<P: CombatProjection>(events: &[CombatEvent], projection: P) -> Vec<ClientUpdate> {
    let mut output = Vec::with_capacity(events.len());
    for event in events {
        projection.render(event, &mut output);
    }
    output
}

pub fn project_combat(events: &[CombatEvent]) -> Vec<ClientUpdate> {
    project_with(events, ClientProjection)
}
