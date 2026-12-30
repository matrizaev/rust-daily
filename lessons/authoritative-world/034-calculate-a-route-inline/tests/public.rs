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
    let to = Position { x: 2, y: 3 };
    let mut worker = InlineNavigator::default();
    let straight = Position { x: 0, y: 3 };
    dispatch_route(&world, &mut worker, ctl, to).unwrap();
    worker.submit(world.create_route_request(ctl, straight).unwrap());
    assert_eq!(world.position(actor), Some(p));
    let result = worker.take_result().unwrap();
    let diagonal = world.create_route_request(ctl, to).unwrap();
    assert_eq!(
        result,
        diagonal.finish(vec![Position { x: to.x, y: p.y }, to])
    );
    let vertical = world.create_route_request(ctl, straight).unwrap();
    assert_eq!(worker.take_result(), Some(vertical.finish(vec![straight])));
    world.apply_route(result).unwrap();
    assert_eq!(world.position(actor), Some(to));
    assert!(worker.take_result().is_none());
}
