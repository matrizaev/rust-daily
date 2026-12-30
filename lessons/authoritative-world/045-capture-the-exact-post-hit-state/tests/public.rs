use rust_daily_lesson::*;

#[test]
fn a_surviving_target_reports_its_positive_health() {
    let mut world = World::default();
    let ctl = ControllerId(1);
    let actor = ActorId(1);
    let p = Position { x: 0, y: 0 };
    let setup = ActorSetup {
        controller: ctl,
        position: p,
        health: 20.try_into().unwrap(),
        attack_power: 7,
        armor: 0,
        exposed: false,
        potential_drop: Some(Item::Hide),
    };
    world.admit(actor, setup).unwrap();
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: ControllerId(2),
                ..setup
            },
        )
        .unwrap();
    let Ok(ActionOutcome::Attack(AttackOutcome::Applied(hit))) =
        world.submit(ctl, Intent::Attack { target: ActorId(2) })
    else {
        panic!("expected hit")
    };
    assert_eq!(hit.damage().get(), 7);
    assert_eq!(
        hit.target_state(),
        PostHitState::Survived(13.try_into().unwrap())
    );
    assert_eq!(world.health(ActorId(2)), Some(13));
}
