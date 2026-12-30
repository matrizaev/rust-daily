use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let mut world = World::default();
    let ctl = ControllerId(7);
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
    let other = ActorId(7);
    let other_ctl = ControllerId(1);
    world
        .admit(
            other,
            ActorSetup {
                controller: other_ctl,
                ..setup
            },
        )
        .unwrap();
    world.remove(actor).unwrap();
    assert_eq!(world.health(actor), None);
    assert_eq!(
        world.submit(ctl, Intent::Move { destination: p }),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        world.submit(other_ctl, Intent::Move { destination: p }),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor: other
        }))
    );
    assert_eq!(world.remove(actor), Err(RemovalError::UnknownActor));
    world.admit(actor, setup).unwrap();
    assert_eq!(world.health(actor), Some(20));
}
