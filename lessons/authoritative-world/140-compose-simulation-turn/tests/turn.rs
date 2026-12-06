use rust_daily_lesson::*;
use std::collections::BTreeMap;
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
    let roster = BTreeMap::from([(BOT_CTL, PLAYER)]);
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
        &roster,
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
    let turn = run_turn(&mut world, Duration::ZERO, [next], [], &roster).unwrap();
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
        &BTreeMap::from([(BOT_CTL, TARGET)]),
    );
    assert_eq!(result, Err(ClockOverflow));
    assert_eq!(world.now(), Duration::MAX);
    assert_eq!(world.position(PLAYER), Some(FAR));
    assert_eq!(world.health(TARGET), Some(40));
}

#[test]
fn autonomous_actions_are_ordered_and_use_fresh_observations() {
    const TARGET_ID: ActorId = ActorId(9);

    fn scenario(admission: [u32; 4]) -> World {
        let mut world = World::default();
        for id in admission {
            // Actor order differs from controller order; the third controller must not act.
            let (controller, health) = if id == 9 { (9, 35) } else { (4 - id, 100) };
            world
                .admit(
                    ActorId(id),
                    actor(ControllerId(controller), ORIGIN, health, 20),
                )
                .unwrap();
        }
        world
    }

    let mut manual = scenario([1, 2, 3, 9]);
    let expected: Vec<_> = [ControllerId(1), ControllerId(2)]
        .into_iter()
        .map(|controller| {
            let outcome = manual.submit(controller, Intent::Attack { target: TARGET_ID });
            assert!(outcome.is_ok());
            AutonomousReport::Action(ActionReport {
                controller,
                outcome,
            })
        })
        .collect();
    assert_eq!(manual.health(TARGET_ID), Some(0));

    for admission in [[1, 2, 3, 9], [9, 3, 2, 1], [3, 9, 1, 2]] {
        for insertion in [[3, 1, 2], [2, 3, 1], [1, 2, 3]] {
            let mut world = scenario(admission);
            let mut roster = BTreeMap::new();
            for id in insertion {
                roster.insert(ControllerId(id), TARGET_ID);
            }
            assert_eq!(run_autonomous_pass(&mut world, &roster), expected);
            assert_eq!(world.health(TARGET_ID), manual.health(TARGET_ID));
        }
    }
}

#[test]
fn removal_invalidates_submissions_but_does_not_edit_the_host_roster() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, ORIGIN, 100, 20))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, NEAR, 80, 13))
        .unwrap();
    let mut roster = BTreeMap::from([(PLAYER_CTL, TARGET), (TARGET_CTL, PLAYER)]);
    world.remove(TARGET).unwrap();
    assert_eq!(
        world.submit(TARGET_CTL, Intent::Attack { target: PLAYER }),
        Err(ActionError::UnknownController)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(
        run_autonomous_pass(&mut world, &roster),
        [
            AutonomousReport::ObservationRejected {
                controller: PLAYER_CTL,
                error: ObservationError::UnknownActor(TARGET)
            },
            AutonomousReport::ObservationRejected {
                controller: TARGET_CTL,
                error: ObservationError::UnknownController
            },
        ]
    );
    // The host retires both the old target and the removed controller's scheduling entry.
    assert_eq!(roster.remove(&PLAYER_CTL), Some(TARGET));
    assert_eq!(roster.remove(&TARGET_CTL), Some(PLAYER));
    world
        .admit(TARGET, actor(TARGET_CTL, NEAR, 80, 13))
        .unwrap();
    assert!(run_autonomous_pass(&mut world, &roster).is_empty());
}

fn actor(
    controller: ControllerId,
    position: Position,
    health: u16,
    attack_power: u16,
) -> ActorSetup {
    ActorSetup {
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
fn the_pass_reports_observation_and_submission_rejections_in_controller_order() {
    let mut world = World::default();
    let missing_target = ActorId(99);
    world
        .admit(PLAYER, actor(PLAYER_CTL, ORIGIN, 100, 20))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, NEAR, 80, 13))
        .unwrap();
    let unknown_controller = ControllerId(0);

    assert!(run_autonomous_pass(&mut world, &BTreeMap::new()).is_empty());
    world
        .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
        .unwrap();
    let roster = BTreeMap::from([
        (unknown_controller, TARGET),
        (TARGET_CTL, missing_target),
        (PLAYER_CTL, TARGET),
    ]);
    assert_eq!(
        run_autonomous_pass(&mut world, &roster),
        [
            AutonomousReport::ObservationRejected {
                controller: unknown_controller,
                error: ObservationError::UnknownController
            },
            AutonomousReport::Action(ActionReport {
                controller: PLAYER_CTL,
                outcome: Err(ActionError::CoolingDown)
            }),
            AutonomousReport::ObservationRejected {
                controller: TARGET_CTL,
                error: ObservationError::UnknownActor(missing_target)
            },
        ]
    );
    assert_eq!(world.health(TARGET), Some(60));
}

#[test]
fn a_policy_controller_can_also_move_collect_loot_and_request_navigation() {
    let mut world = World::default();
    world.admit(BOT, actor(BOT_CTL, ORIGIN, 100, 20)).unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                potential_drop: Some(Item::Hide),
                ..actor(TARGET_CTL, NEAR, 20, 13)
            },
        )
        .unwrap();
    let reports = run_autonomous_pass(&mut world, &BTreeMap::from([(BOT_CTL, TARGET)]));
    assert!(matches!(
        reports.as_slice(),
        [AutonomousReport::Action(ActionReport {
            controller: BOT_CTL,
            outcome: Ok(_)
        })]
    ));
    assert_eq!(
        world.observe(BOT_CTL, TARGET).unwrap().target.liveness,
        Liveness::Dead
    );
    assert_eq!(
        world.observe(TARGET_CTL, BOT).unwrap().own.life,
        ObservedLife::Dead
    );
    assert!(matches!(
        world.submit(BOT_CTL, Intent::Move { destination: NEAR }),
        Ok(ActionOutcome::Movement(MovementOutcome::Moved {
            actor: BOT,
            ..
        }))
    ));
    assert_eq!(
        world.collect_loot(BOT_CTL, TARGET),
        Ok(LootCollected {
            collector: BOT,
            defeated: TARGET,
            item: Item::Hide
        })
    );
    let request = world.create_route_request(BOT_CTL, FAR).unwrap();
    assert_eq!(request.actor(), BOT);
    assert_eq!(
        world.apply_route(request.finish(vec![FAR])),
        Ok(MovementOutcome::Moved {
            actor: BOT,
            from: NEAR,
            to: FAR
        })
    );
}
