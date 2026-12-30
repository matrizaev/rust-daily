use rust_daily_lesson::*;
#[test]
fn contract() {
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
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: ControllerId(2),
                armor: 20,
                ..setup
            },
        )
        .unwrap();
    let a = Intent::Attack { target: ActorId(2) };
    world.set_time(std::time::Duration::MAX);
    assert_eq!(world.submit(ctl, a), Err(ActionError::ClockOverflow));
    assert_eq!(world.health(ActorId(2)), Some(20));
}

#[test]
fn successful_hits_have_independent_two_second_deadlines() {
    use std::time::Duration;
    let mut world = World::default();
    for id in [1, 2] {
        world
            .admit(
                ActorId(id),
                ActorSetup {
                    controller: ControllerId(id),
                    position: Position { x: 0, y: 0 },
                    health: 100.try_into().unwrap(),
                    attack_power: 10,
                    armor: 0,
                    exposed: false,
                    potential_drop: None,
                },
            )
            .unwrap();
    }
    let attack = Intent::Attack { target: ActorId(2) };
    let start = Duration::from_secs(7);
    world.set_time(start);
    world.submit(ControllerId(1), attack).unwrap();
    world
        .submit(ControllerId(2), Intent::Attack { target: ActorId(1) })
        .unwrap();
    assert_eq!(world.health(ActorId(1)), Some(90));
    world.set_time(start + Duration::from_secs(2) - Duration::from_nanos(1));
    assert_eq!(
        world.submit(ControllerId(1), attack),
        Err(ActionError::CoolingDown)
    );
    assert_eq!(world.health(ActorId(2)), Some(90));
    world.set_time(start + Duration::from_secs(2));
    world.submit(ControllerId(1), attack).unwrap();
    assert_eq!(world.health(ActorId(2)), Some(80));
    world.set_time(Duration::MAX);
    assert_eq!(
        world.submit(ControllerId(1), attack),
        Err(ActionError::ClockOverflow)
    );
    assert_eq!(world.health(ActorId(2)), Some(80));
}
