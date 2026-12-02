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
fn observation_is_owned_and_reports_current_facts_at_capture_time() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
        .unwrap();
    let mut snapshot = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        snapshot.own,
        OwnActor {
            id: PLAYER,
            position: ORIGIN,
            life: ObservedLife::Alive(100.try_into().unwrap())
        }
    );
    assert_eq!(
        snapshot.target,
        VisibleActor {
            id: TARGET,
            position: NEAR,
            liveness: Liveness::Alive
        }
    );
    assert!(relocate(&mut world, TARGET_CTL, FAR).is_ok());
    snapshot.target.liveness = Liveness::Dead;
    assert_eq!(snapshot.target.position, NEAR);
    assert_eq!(snapshot.target.liveness, Liveness::Dead);
    assert_eq!(world.health(TARGET), Some(80));
    assert_eq!(
        world.observe(PLAYER_CTL, TARGET).unwrap().target.position,
        FAR
    );
    assert_eq!(
        world.observe(ControllerId(99), TARGET),
        Err(ObservationError::UnknownController)
    );
    assert_eq!(
        world.observe(PLAYER_CTL, ActorId(99)),
        Err(ObservationError::UnknownActor(ActorId(99)))
    );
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
                mode: ControlMode::Autonomous {
                    target: Some(PLAYER),
                },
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
    assert_eq!(
        world.run_autonomous_controller(PLAYER_CTL),
        Err(AutonomousControllerError::NotAutonomous)
    );
    assert!(
        world
            .run_autonomous_controller(TARGET_CTL)
            .unwrap()
            .is_some()
    );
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
    assert!(matches!(
        world.run_autonomous_controller(PLAYER_CTL),
        Ok(Some(_))
    ));
    let seen = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(seen.target.liveness, Liveness::Dead);
    let own = world.observe(TARGET_CTL, PLAYER).unwrap();
    assert_eq!(own.own.life, ObservedLife::Dead);
}
