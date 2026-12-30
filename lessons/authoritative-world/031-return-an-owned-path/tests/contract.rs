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
    let to = Position { x: 4, y: 0 };
    let request = || world.create_route_request(ctl, to).unwrap();
    let direct = request().finish(vec![to]);
    let via = request().finish(vec![Position { x: 1, y: 0 }, to]);
    assert_ne!(direct, via);
    assert_ne!(direct, request().finish(vec![]));
    assert_eq!(direct, request().finish(vec![to]));
    let other = ControllerId(2);
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: other,
                ..setup
            },
        )
        .unwrap();
    let same_path = world
        .create_route_request(other, to)
        .unwrap()
        .finish(vec![to]);
    assert_ne!(direct, same_path);
    let different_end = Position { x: 5, y: 0 };
    let other_goal = world
        .create_route_request(ctl, different_end)
        .unwrap()
        .finish(vec![to]);
    assert_ne!(direct, other_goal);
    world
        .submit(
            ctl,
            Intent::Move {
                destination: Position { x: 2, y: 0 },
            },
        )
        .unwrap();
    let other_start = world
        .create_route_request(ctl, to)
        .unwrap()
        .finish(vec![to]);
    assert_ne!(direct, other_start);
    let _ = [
        RouteApplyError::UnknownActor,
        RouteApplyError::ActorDefeated,
        RouteApplyError::StaleOrigin,
        RouteApplyError::InvalidPath,
    ];
}
