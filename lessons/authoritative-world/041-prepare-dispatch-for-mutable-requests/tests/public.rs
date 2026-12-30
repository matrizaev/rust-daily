use rust_daily_lesson::*;

#[test]
fn rejected_requests_do_not_fill_the_mailbox() {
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
    let to = Position { x: 4, y: 0 };
    assert_eq!(
        dispatch_route(&mut world, &mut worker, ControllerId(8), to),
        Err(DispatchError::RequestRejected(
            RouteRequestError::UnknownController
        ))
    );
    assert_eq!(
        dispatch_route(&mut world, &mut worker, ctl, p),
        Err(DispatchError::RequestRejected(
            RouteRequestError::AlreadyThere
        ))
    );
    assert!(worker.take_request().is_none());
}
