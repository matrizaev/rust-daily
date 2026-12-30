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
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: ControllerId(2),
                ..setup
            },
        )
        .unwrap();
    world
        .submit(ControllerId(2), Intent::Attack { target: actor })
        .unwrap();
    assert_eq!(
        world.create_route_request(ctl, Position { x: 1, y: 0 }),
        Err(RouteRequestError::ActorDefeated)
    );
}
