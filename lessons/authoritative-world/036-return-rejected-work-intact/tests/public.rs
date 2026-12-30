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
    let mut worker = DeferredNavigator::default();
    let a = Position { x: 2, y: 0 };
    let b = Position { x: 3, y: 0 };
    let dynamic: &mut dyn NavigationWorker = &mut worker;
    dispatch_route(&world, dynamic, ctl, a).unwrap();
    let Err(DispatchError::WorkerRejected(rejected)) =
        dispatch_route(&mut world, &mut worker, ctl, b)
    else {
        panic!("expected returned work")
    };
    assert_eq!(worker.take_request().unwrap().destination(), a);
    assert_eq!(rejected.destination(), b);
    worker.submit(rejected).unwrap();
    assert_eq!(worker.take_request().unwrap().destination(), b);
}
