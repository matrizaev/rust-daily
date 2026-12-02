use rust_daily_lesson::*;

const ACTOR: ActorId = ActorId(1);
const CONTROLLER: ControllerId = ControllerId(1);
const ORIGIN: Position = Position { x: 0, y: 0 };
const DESTINATION: Position = Position { x: 4, y: 0 };
const ALTERNATIVE: Position = Position { x: 0, y: 4 };

fn setup() -> ActorSetup {
    ActorSetup {
        mode: ControlMode::External,
        controller: CONTROLLER,
        position: ORIGIN,
        health: 100.try_into().unwrap(),
        attack_power: 20,
        armor: 0,
        exposed: false,
        potential_drop: None,
    }
}

fn scenario() -> World {
    let mut world = World::default();
    world.admit(ACTOR, setup()).unwrap();
    world
}

fn move_to(world: &mut World, destination: Position) -> Result<ActionOutcome, ActionError> {
    world.submit(CONTROLLER, Intent::Move { destination })
}

fn applied(to: Position) -> MovementOutcome {
    MovementOutcome::Moved {
        actor: ACTOR,
        from: ORIGIN,
        to,
    }
}

fn route_to(world: &mut World, destination: Position) -> RouteResult {
    world
        .create_route_request(CONTROLLER, destination)
        .unwrap()
        .finish(vec![destination])
}

#[test]
fn the_request_owns_the_facts_even_after_the_world_is_changed_and_dropped() {
    let mut world = scenario();
    let request = world.create_route_request(CONTROLLER, DESTINATION).unwrap();
    move_to(&mut world, ALTERNATIVE).unwrap();
    drop(world);
    assert_eq!(request.actor(), ACTOR);
    assert_eq!(request.origin(), ORIGIN);
    assert_eq!(request.destination(), DESTINATION);
    let _computed = request.finish(vec![DESTINATION]);
}

#[test]
fn only_world_can_apply_a_well_formed_current_route() {
    let mut world = scenario();
    assert_eq!(
        world.create_route_request(ControllerId(99), DESTINATION),
        Err(RouteRequestError::UnknownController)
    );
    assert_eq!(
        move_to(&mut world, ORIGIN),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor: ACTOR
        }))
    );
    assert_eq!(
        world.create_route_request(CONTROLLER, ORIGIN),
        Err(RouteRequestError::AlreadyThere)
    );
    let invalid = world
        .create_route_request(CONTROLLER, DESTINATION)
        .unwrap()
        .finish(vec![ALTERNATIVE, DESTINATION]);
    assert_eq!(
        world.apply_route(invalid),
        Err(RouteApplyError::InvalidPath)
    );
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
    let valid = route_to(&mut world, DESTINATION);
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
    assert_eq!(world.apply_route(valid), Ok(applied(DESTINATION)));
    assert_eq!(world.position(ACTOR), Some(DESTINATION));
}

#[derive(Default)]
struct RecordingNavigator {
    request: Option<RouteRequest>,
}

impl NavigationWorker for RecordingNavigator {
    fn submit(&mut self, request: RouteRequest) -> Result<(), RouteRequest> {
        self.request = Some(request);
        Ok(())
    }
}

#[test]
fn dispatch_accepts_an_alternative_worker_without_giving_it_world_access() {
    let mut world = scenario();
    let bot = ControllerId(2);
    world
        .admit(
            ActorId(2),
            ActorSetup {
                mode: ControlMode::Autonomous { target: None },
                controller: bot,
                ..setup()
            },
        )
        .unwrap();
    let mut worker = RecordingNavigator::default();
    assert_eq!(
        dispatch_route(&mut world, &mut worker, ControllerId(99), DESTINATION),
        Err(DispatchError::RequestRejected(
            RouteRequestError::UnknownController
        ))
    );
    assert!(worker.request.is_none());
    assert_eq!(
        dispatch_route(&mut world, &mut worker, bot, DESTINATION),
        Err(DispatchError::RequestRejected(
            RouteRequestError::NotExternal
        ))
    );
    assert!(worker.request.is_none());
    dispatch_route(&mut world, &mut worker, CONTROLLER, DESTINATION).unwrap();
    assert_eq!(worker.request.unwrap().destination(), DESTINATION);
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
}

#[test]
fn composition_selects_a_worker_at_runtime_without_boxing_the_workers() {
    let mut world = scenario();
    let mut inline = InlineNavigator::default();
    let mut deferred = DeferredNavigator::default();
    let diagonal = Position { x: 3, y: 4 };
    let worker = select_worker(WorkerMode::Inline, &mut inline, &mut deferred);
    dispatch_route(&mut world, worker, CONTROLLER, diagonal).unwrap();
    assert!(deferred.take_request().is_none());
    let local_route = inline.take_result().unwrap();
    assert_eq!(world.apply_route(local_route), Ok(applied(diagonal)));
    let worker = select_worker(WorkerMode::Deferred, &mut inline, &mut deferred);
    dispatch_route(&mut world, worker, CONTROLLER, DESTINATION).unwrap();
    assert!(inline.take_result().is_none());
    let request = deferred.take_request().unwrap();
    assert_eq!(request.destination(), DESTINATION);
    assert_eq!(world.position(ACTOR), Some(diagonal));
}

#[test]
fn deferred_results_cannot_cross_actor_admissions_even_at_the_same_position() {
    let mut world = scenario();
    let first = route_to(&mut world, DESTINATION);
    let missing = route_to(&mut world, DESTINATION);
    assert_eq!(world.remove(ActorId(99)), Err(RemovalError::UnknownActor));
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
    world.remove(ACTOR).unwrap();
    assert_eq!(
        world.apply_route(missing),
        Err(RouteApplyError::UnknownActor)
    );
    assert_eq!(
        move_to(&mut world, DESTINATION),
        Err(ActionError::UnknownController)
    );
    world.admit(ACTOR, setup()).unwrap();
    assert_eq!(
        world.apply_route(first),
        Err(RouteApplyError::StaleLifetime)
    );
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
    let current = route_to(&mut world, DESTINATION);
    assert!(world.apply_route(current).is_ok());
}

#[test]
fn moves_and_new_destinations_invalidate_old_results_but_nonlethal_damage_does_not() {
    let mut world = scenario();
    let outdated = route_to(&mut world, DESTINATION);
    let moved = Intent::Move {
        destination: ALTERNATIVE,
    };
    world.submit(CONTROLLER, moved).unwrap();
    move_to(&mut world, ORIGIN).unwrap();
    assert_eq!(
        world.apply_route(outdated),
        Err(RouteApplyError::StaleRevision)
    );
    let old = route_to(&mut world, DESTINATION);
    let new = route_to(&mut world, ALTERNATIVE);
    assert_eq!(world.apply_route(old), Err(RouteApplyError::StaleRevision));
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: ControllerId(2),
                ..setup()
            },
        )
        .unwrap();
    world
        .submit(ControllerId(2), Intent::Attack { target: ACTOR })
        .unwrap();
    assert_eq!(
        move_to(&mut world, ORIGIN),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor: ACTOR
        }))
    );
    assert_eq!(world.health(ACTOR), Some(80));
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
    assert_eq!(world.apply_route(new), Ok(applied(ALTERNATIVE)));
}

#[test]
fn a_current_lifetime_and_revision_do_not_authorize_a_defeated_actor() {
    let mut world = scenario();
    world
        .admit(
            ActorId(2),
            ActorSetup {
                controller: ControllerId(2),
                attack_power: 100,
                ..setup()
            },
        )
        .unwrap();
    let result = route_to(&mut world, DESTINATION);
    world
        .submit(ControllerId(2), Intent::Attack { target: ACTOR })
        .unwrap();
    assert_eq!(world.life_of(ACTOR), Some(ActorLife::Dead { loot: None }));
    assert_eq!(
        world.create_route_request(CONTROLLER, DESTINATION),
        Err(RouteRequestError::ActorDefeated)
    );
    assert_eq!(
        world.apply_route(result),
        Err(RouteApplyError::ActorDefeated)
    );
    assert_eq!(world.position(ACTOR), Some(ORIGIN));
}

#[test]
fn a_full_mailbox_returns_the_original_request_for_retry() {
    let mut world = scenario();
    let mut worker = DeferredNavigator::default();
    dispatch_route(&mut world, &mut worker, CONTROLLER, DESTINATION).unwrap();
    let Err(DispatchError::WorkerRejected(request)) =
        dispatch_route(&mut world, &mut worker, CONTROLLER, ALTERNATIVE)
    else {
        panic!("a full mailbox must return the request");
    };
    assert_eq!(request.origin(), ORIGIN);
    assert_eq!(request.destination(), ALTERNATIVE);
    let older = worker.take_request().unwrap().finish(vec![DESTINATION]);
    worker.submit(request).unwrap();
    let current = worker.take_request().unwrap().finish(vec![ALTERNATIVE]);
    assert_eq!(
        world.apply_route(older),
        Err(RouteApplyError::StaleRevision)
    );
    assert_eq!(world.apply_route(current), Ok(applied(ALTERNATIVE)));
}
