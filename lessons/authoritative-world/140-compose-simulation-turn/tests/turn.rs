use rust_daily_lesson::*;
use std::time::Duration;

const PLAYER: ActorId = ActorId(1);
const BOT: ActorId = ActorId(2);
const TARGET: ActorId = ActorId(3);
const PLAYER_CTL: ControllerId = ControllerId(1);
const BOT_CTL: ControllerId = ControllerId(2);
const TARGET_CTL: ControllerId = ControllerId(3);
const ORIGIN: Position = Position { x: 0, y: 0 };
const NEAR: Position = Position { x: 1, y: 0 };
const FAR: Position = Position { x: 5, y: 0 };

fn attack(controller: ControllerId, target: ActorId) -> TurnInput {
    TurnInput::Intent {
        controller,
        intent: Intent::Attack { target },
    }
}

fn fixture() -> World {
    let mut world = World::default();
    for (id, controller, position) in [
        (PLAYER, PLAYER_CTL, FAR),
        (BOT, BOT_CTL, ORIGIN),
        (TARGET, TARGET_CTL, ORIGIN),
    ] {
        world
            .admit(
                id,
                ActorSetup {
                    controller,
                    mode: if id == BOT {
                        ControlMode::Autonomous { target: None }
                    } else {
                        ControlMode::External
                    },
                    position,
                    health: 40.try_into().unwrap(),
                    attack_power: 20,
                    armor: 0,
                    exposed: false,
                    potential_drop: (id == TARGET).then_some(Item::Hide),
                },
            )
            .unwrap();
    }
    world
}

#[test]
fn turn_applies_routes_then_explicit_inputs_then_autonomous_policy() {
    let mut world = fixture();
    world
        .submit(PLAYER_CTL, Intent::Move { destination: NEAR })
        .unwrap();
    world
        .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
        .unwrap();
    world
        .submit(PLAYER_CTL, Intent::Move { destination: FAR })
        .unwrap();
    world.set_autonomous_target(BOT_CTL, Some(PLAYER)).unwrap();
    let old = world
        .create_route_request(PLAYER_CTL, ORIGIN)
        .unwrap()
        .finish(vec![ORIGIN]);
    let next = world
        .create_route_request(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let result = run_turn(
        &mut world,
        ATTACK_COOLDOWN,
        [old, next],
        [
            attack(ControllerId(99), TARGET),
            attack(PLAYER_CTL, TARGET),
            TurnInput::Loot {
                controller: PLAYER_CTL,
                defeated: TARGET,
            },
            TurnInput::Intent {
                controller: PLAYER_CTL,
                intent: Intent::Move { destination: FAR },
            },
        ],
    )
    .unwrap();
    assert_eq!(world.now(), ATTACK_COOLDOWN);
    assert_eq!(
        result.routes,
        [
            Err(RouteApplyError::StaleRevision),
            Ok(MovementOutcome::Moved {
                actor: PLAYER,
                from: FAR,
                to: NEAR
            })
        ]
    );
    let [
        InputReport::Action(rejected),
        InputReport::Action(attack),
        InputReport::Loot {
            controller,
            outcome,
        },
        InputReport::Action(movement),
    ] = result.inputs.as_slice()
    else {
        panic!("expected four ordered input reports");
    };
    assert_eq!(rejected.outcome, Err(ActionError::UnknownController));
    assert_eq!(attack.controller, PLAYER_CTL);
    let Ok(ActionOutcome::Attack(AttackOutcome::Applied(hit))) = &attack.outcome else {
        panic!("expected applied attack");
    };
    assert_eq!(hit.target(), TARGET);
    assert_eq!(hit.damage().get(), 20);
    assert_eq!(hit.target_state(), PostHitState::Defeated);
    assert_eq!(*controller, PLAYER_CTL);
    assert_eq!(
        *outcome,
        Ok(LootCollected {
            collector: PLAYER,
            defeated: TARGET,
            item: Item::Hide
        })
    );
    assert_eq!(
        movement.outcome,
        Ok(ActionOutcome::Movement(MovementOutcome::Moved {
            actor: PLAYER,
            from: NEAR,
            to: FAR
        }))
    );
    assert!(result.autonomous.is_empty()); // Observe after the player moves out of range.
    assert_eq!(world.health(PLAYER), Some(40));
    assert_eq!(world.inventory(PLAYER), Some([Item::Hide].as_slice()));

    let next = world
        .create_route_request(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let turn = run_turn(&mut world, Duration::ZERO, [next], []).unwrap();
    assert_eq!(turn.autonomous.len(), 1);
    let [AutonomousReport::Action(report)] = turn.autonomous.as_slice() else {
        panic!("expected one executed autonomous intent");
    };
    assert_eq!(report.controller, BOT_CTL);
    assert!(report.outcome.is_ok());
    assert_eq!(world.health(PLAYER), Some(0)); // The third default-seed attack is critical.
}

#[test]
fn overflow_stops_the_turn_before_routes_or_inputs_change_the_world() {
    let mut world = fixture();
    world.advance(Duration::MAX).unwrap();
    let route = world
        .create_route_request(PLAYER_CTL, NEAR)
        .unwrap()
        .finish(vec![NEAR]);
    let result = run_turn(
        &mut world,
        Duration::from_nanos(1),
        [route],
        [attack(PLAYER_CTL, TARGET)],
    );
    assert_eq!(result, Err(ClockOverflow));
    assert_eq!(world.now(), Duration::MAX);
    assert_eq!(world.position(PLAYER), Some(FAR));
    assert_eq!(world.health(TARGET), Some(40));
}

#[test]
fn autonomous_actions_are_ordered_and_use_fresh_observations() {
    const TARGET_ID: ActorId = ActorId(9);

    fn scenario(admission: [u32; 4], bots: bool) -> World {
        let mut world = World::default();
        for id in admission {
            // Controller order deliberately differs from actor order.
            let (controller, health): (u32, u16) = if id == 9 { (9, 35) } else { (4 - id, 100) };
            world
                .admit(
                    ActorId(id),
                    ActorSetup {
                        controller: ControllerId(controller),
                        mode: if bots && id != 9 {
                            ControlMode::Autonomous { target: None }
                        } else {
                            ControlMode::External
                        },
                        position: ORIGIN,
                        health: health.try_into().unwrap(),
                        attack_power: 20,
                        armor: 0,
                        exposed: false,
                        potential_drop: None,
                    },
                )
                .unwrap();
        }
        world
    }

    fn simulate(admission: [u32; 4], roster: [u32; 3]) -> (Vec<AutonomousReport>, Option<u16>) {
        let mut world = scenario(admission, true);
        assert!(world.run_autonomous().is_empty());
        assert_eq!(
            world.submit(ControllerId(1), Intent::Attack { target: TARGET_ID }),
            Err(ActionError::NotExternal)
        );
        for id in roster {
            world
                .set_autonomous_target(ControllerId(id), Some(TARGET_ID))
                .unwrap();
        }
        let reports = run_turn(&mut world, Duration::ZERO, [], [])
            .unwrap()
            .autonomous;
        (reports, world.health(TARGET_ID))
    }

    let mut manual = scenario([1, 2, 3, 9], false);
    let intended = Intent::Attack { target: TARGET_ID };
    let expected: Vec<_> = [ControllerId(1), ControllerId(2)]
        .into_iter()
        .map(|controller| {
            let outcome = manual.submit(controller, intended);
            assert!(outcome.is_ok());
            AutonomousReport::Action(ActionReport {
                controller,
                outcome,
            })
        })
        .collect();
    assert_eq!(manual.health(TARGET_ID), Some(0));

    for (admission, roster) in [
        ([1, 2, 3, 9], [3, 1, 2]),
        ([9, 3, 2, 1], [2, 3, 1]),
        ([3, 9, 1, 2], [1, 2, 3]),
        ([2, 1, 9, 3], [3, 2, 1]),
    ] {
        // Controller 3 would have proposed an obsolete attack from a pre-commit view.
        assert_eq!(simulate(admission, roster), (expected.clone(), Some(0)));
    }
}

#[test]
fn removal_clears_assignment_and_autonomous_target_references() {
    let mut world = World::default();
    let target = actor(TARGET_CTL, NEAR, 80, 20);
    let controller = ActorSetup {
        mode: ControlMode::Autonomous { target: None },
        ..actor(PLAYER_CTL, ORIGIN, 100, 15)
    };
    world.admit(TARGET, target).unwrap();
    world.admit(PLAYER, controller).unwrap();
    assert!(world.run_autonomous().is_empty());
    assert_eq!(
        world.submit(PLAYER_CTL, Intent::Move { destination: FAR }),
        Err(ActionError::NotExternal)
    );
    assert_eq!(
        world.create_route_request(PLAYER_CTL, FAR),
        Err(RouteRequestError::NotExternal)
    );
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::NotExternal)
    );
    assert_eq!(
        world.set_autonomous_target(TARGET_CTL, Some(PLAYER)),
        Err(ControllerConfigurationError::NotAutonomous)
    );
    assert_eq!(
        world.set_autonomous_target(PLAYER_CTL, Some(ActorId(99))),
        Err(ControllerConfigurationError::UnknownTarget)
    );
    world
        .set_autonomous_target(PLAYER_CTL, Some(TARGET))
        .unwrap();
    world.remove(TARGET).unwrap();
    assert_eq!(
        world.submit(TARGET_CTL, Intent::Attack { target: PLAYER }),
        Err(ActionError::UnknownController)
    );
    world.admit(TARGET, target).unwrap();
    assert!(world.run_autonomous().is_empty()); // A reused ID does not restore the old target.
    world.remove(PLAYER).unwrap();
    assert_eq!(
        world.set_autonomous_target(PLAYER_CTL, Some(TARGET)),
        Err(ControllerConfigurationError::UnknownController)
    );
    world
        .admit(PLAYER, actor(PLAYER_CTL, ORIGIN, 100, 15))
        .unwrap();
    assert!(
        world
            .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
            .is_ok()
    );
}

fn actor(
    controller: ControllerId,
    position: Position,
    health: u16,
    attack_power: u16,
) -> ActorSetup {
    ActorSetup {
        mode: ControlMode::External,
        controller,
        position,
        health: health.try_into().unwrap(),
        attack_power,
        armor: 0,
        exposed: false,
        potential_drop: None,
    }
}

#[test]
fn an_unknown_autonomous_target_rejects_admission_without_claiming_either_id() {
    let mut world = World::default();
    let bot = |target| ActorSetup {
        mode: ControlMode::Autonomous {
            target: Some(target),
        },
        ..actor(PLAYER_CTL, ORIGIN, 100, 20)
    };
    assert_eq!(
        world.admit(PLAYER, bot(TARGET)),
        Err(AdmissionError::UnknownAutonomousTarget)
    );
    assert_eq!(world.life_of(PLAYER), None);
    assert_eq!(
        world.observe(PLAYER_CTL, TARGET),
        Err(ObservationError::UnknownController)
    );
    world
        .admit(TARGET, actor(TARGET_CTL, NEAR, 20, 13))
        .unwrap();
    world.admit(PLAYER, bot(TARGET)).unwrap();
    assert_eq!(
        world.observe(PLAYER_CTL, ActorId(99)),
        Err(ObservationError::UnknownActor(ActorId(99)))
    );
    assert_eq!(
        world.set_autonomous_target(ControllerId(99), None),
        Err(ControllerConfigurationError::UnknownController)
    );
    assert_eq!(
        world.set_autonomous_target(TARGET_CTL, Some(PLAYER)),
        Err(ControllerConfigurationError::NotAutonomous)
    );
    world.set_autonomous_target(PLAYER_CTL, None).unwrap();
    assert!(world.run_autonomous().is_empty());
    world
        .set_autonomous_target(PLAYER_CTL, Some(TARGET))
        .unwrap();
    world
        .set_autonomous_target(PLAYER_CTL, Some(TARGET))
        .unwrap();
    assert_eq!(
        world.set_autonomous_target(PLAYER_CTL, Some(ActorId(99))),
        Err(ControllerConfigurationError::UnknownTarget)
    );
    assert!(matches!(
        world.run_autonomous().as_slice(),
        [AutonomousReport::Action(_)]
    ));
    let seen = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(seen.target.liveness, Liveness::Dead);
    let own = world.observe(TARGET_CTL, PLAYER).unwrap();
    assert_eq!(own.own.life, ObservedLife::Dead);
}
