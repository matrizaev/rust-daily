use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world = World::default();
    let ctl = ControllerId(1);
    let actor = ActorId(1);
    let p = Position { x: 0, y: 0 };
    let setup = ActorSetup {
        controller: ctl,
        position: p,
        health: 20.try_into().unwrap(),
        attack_power: 20,
        armor: 0,
        exposed: false,
        potential_drop: Some(Item::Hide),
    };
    world.admit(actor, setup).unwrap();
    assert_eq!(world.now(), std::time::Duration::ZERO);
    assert_eq!(
        world.submit(ctl, Intent::Move { destination: p }),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor
        }))
    );
    let to = Position { x: 1, y: 0 };
    assert_eq!(
        world.submit(ctl, Intent::Move { destination: to }),
        Ok(ActionOutcome::Movement(MovementOutcome::Moved {
            actor,
            from: p,
            to
        }))
    );
}
