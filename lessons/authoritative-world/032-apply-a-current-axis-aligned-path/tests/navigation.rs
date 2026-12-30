use rust_daily_lesson::*;

const ACTOR: ActorId = ActorId(1);
const CONTROLLER: ControllerId = ControllerId(1);
const ORIGIN: Position = Position { x: 0, y: 0 };
const DESTINATION: Position = Position { x: 4, y: 0 };
const ALTERNATIVE: Position = Position { x: 0, y: 4 };

fn setup() -> ActorSetup {
    ActorSetup {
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

#[test]
fn a_defeated_actor_cannot_request_or_apply_a_route() {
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
fn a_route_cannot_move_an_actor_from_a_stale_origin() {
    let mut world = scenario();
    let route = route_to(&mut world, DESTINATION);
    move_to(&mut world, ALTERNATIVE).unwrap();
    assert_eq!(world.apply_route(route), Err(RouteApplyError::StaleOrigin));
    assert_eq!(world.position(ACTOR), Some(ALTERNATIVE));
}
#[test]
fn validates_every_segment_and_the_final_position_before_moving() {
    let mut world = scenario();
    let end = Position { x: 4, y: 4 };
    for path in [
        vec![],
        vec![ALTERNATIVE],
        vec![ALTERNATIVE, ALTERNATIVE, end],
        vec![Position { x: 2, y: 4 }, end],
    ] {
        let route = world
            .create_route_request(CONTROLLER, end)
            .unwrap()
            .finish(path);
        assert_eq!(world.apply_route(route), Err(RouteApplyError::InvalidPath));
        assert_eq!(world.position(ACTOR), Some(ORIGIN));
    }
    let route = world
        .create_route_request(CONTROLLER, end)
        .unwrap()
        .finish(vec![ALTERNATIVE, end]);
    assert_eq!(world.apply_route(route), Ok(applied(end)));
    assert_eq!(world.position(ACTOR), Some(end));
}
