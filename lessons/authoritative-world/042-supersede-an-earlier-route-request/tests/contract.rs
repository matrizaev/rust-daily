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
    let to = Position { x: 2, y: 0 };
    let later = Position { x: 3, y: 0 };
    let old = world
        .create_route_request(ctl, to)
        .unwrap()
        .finish(vec![to]);
    let current = world
        .create_route_request(ctl, later)
        .unwrap()
        .finish(vec![later]);
    assert_eq!(world.apply_route(old), Err(RouteApplyError::StaleRevision));
    assert_eq!(world.position(actor), Some(p));
    assert_eq!(
        world.create_route_request(ctl, p),
        Err(RouteRequestError::AlreadyThere)
    );
    world.apply_route(current).unwrap();
    assert_eq!(world.position(actor), Some(later));
    let pending = world
        .create_route_request(ctl, to)
        .unwrap()
        .finish(vec![to]);
    world.submit(ctl, Intent::Move { destination: p }).unwrap();
    assert_eq!(
        world.apply_route(pending),
        Err(RouteApplyError::StaleRevision)
    );
    assert_eq!(world.position(actor), Some(p));
}
