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
    let old = world
        .create_route_request(ctl, to)
        .unwrap()
        .finish(vec![to]);
    for destination in [Position { x: 1, y: 0 }, p] {
        world.submit(ctl, Intent::Move { destination }).unwrap();
    }
    assert_eq!(world.apply_route(old), Err(RouteApplyError::StaleRevision));
    let valid = world
        .create_route_request(ctl, to)
        .unwrap()
        .finish(vec![to]);
    world.submit(ctl, Intent::Move { destination: p }).unwrap();
    world.apply_route(valid).unwrap();
}

#[test]
fn request_application_and_direct_movement_distinguish_exhaustion() {
    let _ = RouteRequestError::RevisionExhausted;
    let _ = RouteApplyError::RevisionExhausted;
    let _ = ActionError::RevisionExhausted;
}
