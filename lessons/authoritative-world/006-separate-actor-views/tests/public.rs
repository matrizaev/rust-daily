use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let position = Position { x: 1, y: 2 };
    let view = Observation {
        own: OwnActor {
            id: ActorId(1),
            position,
            life: ObservedLife::Dead,
        },
        target: VisibleActor {
            id: ActorId(2),
            position,
            liveness: Liveness::Alive,
        },
    };
    assert_ne!(view.own.id, view.target.id);
    assert_eq!(view.target.liveness, Liveness::Alive);
}

#[test]
fn living_owner_and_defeated_target_have_distinct_views() {
    let health = 7.try_into().unwrap();
    let view = Observation {
        own: OwnActor {
            id: ActorId(1),
            position: Position { x: 0, y: 0 },
            life: ObservedLife::Alive(health),
        },
        target: VisibleActor {
            id: ActorId(2),
            position: Position { x: 1, y: 0 },
            liveness: Liveness::Dead,
        },
    };
    assert_eq!(view.own.life, ObservedLife::Alive(health));
    assert_eq!(view.target.liveness, Liveness::Dead);
    assert_ne!(
        ObservationError::UnknownController,
        ObservationError::UnknownActor(view.target.id)
    );
}
