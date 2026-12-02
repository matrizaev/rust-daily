use rust_daily_lesson::*;

const PLAYER: ActorId = ActorId(1);
const PLAYER_CTL: ControllerId = ControllerId(10);
const TARGET_CTL: ControllerId = ControllerId(20);
const TARGET: ActorId = ActorId(2);
const ORIGIN: Position = Position { x: 0, y: 0 };
const NEAR: Position = Position { x: 1, y: 0 };
const FAR: Position = Position { x: 5, y: 0 };

fn actor(
    controller: ControllerId,
    health: u16,
    attack_power: u16,
    position: Position,
) -> ActorSetup {
    ActorSetup {
        mode: ControlMode::External,
        controller,
        health: health.try_into().unwrap(),
        attack_power,
        position,
        armor: 0,
        exposed: false,
        potential_drop: None,
    }
}
fn attack(
    world: &mut World,
    controller: ControllerId,
    target: ActorId,
) -> Result<ActionOutcome, ActionError> {
    world.submit(controller, Intent::Attack { target })
}

fn relocate(
    world: &mut World,
    controller: ControllerId,
    destination: Position,
) -> Result<ActionOutcome, ActionError> {
    world.submit(controller, Intent::Move { destination })
}

#[test]
fn duplicate_admission_preserves_the_live_actor() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    assert_eq!(
        world.admit(PLAYER, actor(TARGET_CTL, 40, 15, FAR)),
        Err(AdmissionError::ActorAlreadyExists)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.position(PLAYER), Some(ORIGIN));
}

#[test]
fn assigned_actor_powers_the_hit_and_unassigned_controller_cannot_attack() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
        .unwrap();
    assert_eq!(
        world.admit(ActorId(3), actor(TARGET_CTL, 30, 99, NEAR)),
        Err(AdmissionError::ControllerAlreadyAssigned)
    );
    assert_eq!(
        attack(&mut world, ControllerId(99), PLAYER),
        Err(ActionError::UnknownController)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert!(attack(&mut world, TARGET_CTL, PLAYER).is_ok());
    assert_eq!(world.health(PLAYER), Some(87));
}

#[test]
fn only_the_assigned_living_actor_can_move() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 20, 10, NEAR))
        .unwrap();
    assert_eq!(
        relocate(&mut world, ControllerId(99), FAR),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        relocate(&mut world, PLAYER_CTL, ORIGIN),
        Ok(ActionOutcome::Movement(MovementOutcome::Unchanged {
            actor: PLAYER
        }))
    );
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(
        relocate(&mut world, TARGET_CTL, FAR),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.position(TARGET), Some(NEAR));
    let first = relocate(&mut world, PLAYER_CTL, FAR);
    relocate(&mut world, PLAYER_CTL, ORIGIN).unwrap();
    assert_eq!(
        first,
        Ok(ActionOutcome::Movement(MovementOutcome::Moved {
            actor: PLAYER,
            from: ORIGIN,
            to: FAR
        }))
    );
    assert_eq!(world.position(PLAYER), Some(ORIGIN));
}

#[test]
fn a_policy_intent_and_a_player_intent_use_the_same_operation() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                mode: ControlMode::Autonomous { target: None },
                ..actor(TARGET_CTL, 80, 13, NEAR)
            },
        )
        .unwrap();
    let proposal = decide_attack(&world.observe(TARGET_CTL, PLAYER).unwrap()).unwrap();
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(
        world.submit(TARGET_CTL, proposal),
        Err(ActionError::NotExternal)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert!(world.run_autonomous().is_empty());
    world
        .set_autonomous_target(TARGET_CTL, Some(PLAYER))
        .unwrap();
    assert_eq!(world.run_autonomous().len(), 1);
    assert!(
        world
            .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
            .is_ok()
    );
    assert_eq!(world.health(PLAYER), Some(87));
    assert_eq!(world.health(TARGET), Some(60));
}

#[test]
fn loot_is_an_independent_authorized_transfer() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                potential_drop: Some(Item::Hide),
                ..actor(TARGET_CTL, 20, 13, NEAR)
            },
        )
        .unwrap();
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::TargetAlive)
    );
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Dead {
            loot: Some(Item::Hide)
        })
    );
    assert_eq!(world.inventory(PLAYER), Some([].as_slice()));
    assert_eq!(
        world.collect_loot(ControllerId(99), TARGET),
        Err(LootError::UnknownController)
    );
    assert_eq!(
        world.collect_loot(TARGET_CTL, TARGET),
        Err(LootError::CollectorDefeated)
    );
    assert!(relocate(&mut world, PLAYER_CTL, FAR).is_ok());
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::OutOfRange)
    );
    assert_eq!(world.health(TARGET), Some(0));
    assert!(relocate(&mut world, PLAYER_CTL, ORIGIN).is_ok());
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Ok(LootCollected {
            collector: PLAYER,
            defeated: TARGET,
            item: Item::Hide
        })
    );
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::NoLoot)
    );
    assert_eq!(world.inventory(PLAYER), Some([Item::Hide].as_slice()));
}

#[test]
fn autonomous_actions_are_ordered_and_use_fresh_observations() {
    const TARGET_ID: ActorId = ActorId(9);

    fn scenario(admission: [u32; 4], bots: bool) -> World {
        let mut world = World::default();
        for id in admission {
            // Controller order deliberately differs from actor order.
            let (controller, health) = if id == 9 { (9, 35) } else { (4 - id, 100) };
            world
                .admit(
                    ActorId(id),
                    ActorSetup {
                        mode: if bots && id != 9 {
                            ControlMode::Autonomous { target: None }
                        } else {
                            ControlMode::External
                        },
                        ..actor(ControllerId(controller), health, 20, ORIGIN)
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
        let reports = world.run_autonomous();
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
    let target = actor(TARGET_CTL, 80, 20, NEAR);
    let controller = ActorSetup {
        mode: ControlMode::Autonomous { target: None },
        ..actor(PLAYER_CTL, 100, 15, ORIGIN)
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
        .admit(PLAYER, actor(PLAYER_CTL, 100, 15, ORIGIN))
        .unwrap();
    assert!(
        world
            .submit(PLAYER_CTL, Intent::Attack { target: TARGET })
            .is_ok()
    );
}

#[test]
fn an_unknown_autonomous_target_rejects_admission_without_claiming_either_id() {
    let mut world = World::default();
    let bot = |target| ActorSetup {
        mode: ControlMode::Autonomous {
            target: Some(target),
        },
        ..actor(PLAYER_CTL, 100, 20, ORIGIN)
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
        .admit(TARGET, actor(TARGET_CTL, 20, 13, NEAR))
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
