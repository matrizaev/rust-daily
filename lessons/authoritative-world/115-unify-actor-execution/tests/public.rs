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
        controller,
        health: health.try_into().unwrap(),
        attack_power,
        position,
    }
}

#[test]
fn duplicate_admission_preserves_the_live_actor() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(!world.admit(PLAYER, actor(TARGET_CTL, 40, 15, FAR)));
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.position(PLAYER), Some(ORIGIN));
}

#[test]
fn world_applies_hits_and_handles_missing_targets() {
    let mut world = World::default();
    assert!(world.admit(TARGET, actor(TARGET_CTL, 30, 10, NEAR)));
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert_eq!(
        world.submit(PLAYER_CTL, Intent::Attack { target: TARGET }),
        Ok(())
    );
    assert_eq!(world.health(TARGET), Some(10));
    assert_eq!(
        world.submit(PLAYER_CTL, Intent::Attack { target: TARGET }),
        Ok(())
    );
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        world.submit(
            PLAYER_CTL,
            Intent::Attack {
                target: ActorId(99)
            }
        ),
        Err(ActionError::UnknownActor)
    );
}

#[test]
fn assigned_actor_powers_the_hit_and_unassigned_controller_cannot_attack() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    assert!(!world.admit(ActorId(3), actor(TARGET_CTL, 30, 99, NEAR)));
    assert_eq!(
        world.submit(ControllerId(99), Intent::Attack { target: PLAYER }),
        Err(ActionError::UnknownController)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(
        world.submit(TARGET_CTL, Intent::Attack { target: PLAYER }),
        Ok(())
    );
    assert_eq!(world.health(PLAYER), Some(87));
}

#[test]
fn only_the_assigned_living_actor_can_move() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 20, 10, NEAR)));
    assert_eq!(
        world.move_actor(ControllerId(99), FAR),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        world.submit(PLAYER_CTL, Intent::Attack { target: TARGET }),
        Ok(())
    );
    assert_eq!(
        world.move_actor(TARGET_CTL, FAR),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.position(TARGET), Some(NEAR));
    assert_eq!(world.move_actor(PLAYER_CTL, FAR), Ok(()));
    assert_eq!(world.position(PLAYER), Some(FAR));
}

#[test]
fn observation_is_owned_and_reports_current_facts_at_capture_time() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    let mut snapshot = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        snapshot.own,
        ObservedActor {
            id: PLAYER,
            position: ORIGIN,
            health: 100
        }
    );
    assert_eq!(
        snapshot.target,
        ObservedActor {
            id: TARGET,
            position: NEAR,
            health: 80
        }
    );
    assert_eq!(world.move_actor(TARGET_CTL, FAR), Ok(()));
    snapshot.target.health = 1;
    assert_eq!(snapshot.target.position, NEAR);
    assert_eq!(snapshot.target.health, 1);
    assert_eq!(world.health(TARGET), Some(80));
    assert_eq!(
        world.observe(PLAYER_CTL, TARGET).unwrap().target.position,
        FAR
    );
    assert_eq!(
        world.observe(ControllerId(99), TARGET),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        world.observe(PLAYER_CTL, ActorId(99)),
        Err(ActionError::UnknownActor)
    );
}

#[test]
fn deciding_does_not_attack_and_declines_a_distant_or_self_target() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    assert_eq!(
        decide_attack(&world.observe(PLAYER_CTL, TARGET).unwrap()),
        Some(Intent::Attack { target: TARGET })
    );
    assert_eq!(world.health(TARGET), Some(80));
    assert_eq!(
        decide_attack(&world.observe(PLAYER_CTL, PLAYER).unwrap()),
        None
    );
    assert_eq!(world.move_actor(TARGET_CTL, FAR), Ok(()));
    assert_eq!(
        decide_attack(&world.observe(PLAYER_CTL, TARGET).unwrap()),
        None
    );
}

#[test]
fn a_policy_intent_and_a_player_intent_use_the_same_operation() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    let proposal = decide_attack(&world.observe(TARGET_CTL, PLAYER).unwrap()).unwrap();
    assert_eq!(world.submit(TARGET_CTL, proposal), Ok(()));
    assert_eq!(
        world.submit(PLAYER_CTL, Intent::Attack { target: TARGET }),
        Ok(())
    );
    assert_eq!(world.health(PLAYER), Some(87));
    assert_eq!(world.health(TARGET), Some(60));
}
