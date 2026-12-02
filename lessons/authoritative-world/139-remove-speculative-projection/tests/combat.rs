use rust_daily_lesson::*;
use std::time::Duration;

const PLAYER: ActorId = ActorId(1);
const PLAYER_CTL: ControllerId = ControllerId(10);
const TARGET_CTL: ControllerId = ControllerId(20);
const TARGET: ActorId = ActorId(2);
const ORIGIN: Position = Position { x: 0, y: 0 };
const NEAR: Position = Position { x: 1, y: 0 };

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
        armor: 0,
        exposed: false,
        drop: None,
    }
}
fn attack(
    world: &mut World,
    controller: ControllerId,
    target: ActorId,
) -> Result<ActionOutcome, ActionError> {
    world.submit(controller, Intent::Attack { target })
}

#[test]
fn elapsed_time_is_monotonic_and_clock_overflow_is_atomic() {
    let mut world = World::default();
    world.advance(Duration::from_secs(9)).unwrap();
    world.advance(Duration::ZERO).unwrap();
    world.advance(Duration::from_secs(1)).unwrap();
    assert_eq!(world.now(), Duration::from_secs(10));
    assert_eq!(world.advance(Duration::MAX), Err(ClockOverflow));
    assert_eq!(world.now(), Duration::from_secs(10));
}

#[test]
fn a_legal_blocked_attack_spends_a_roll_and_starts_the_cooldown() {
    let mut world = World::with_roll_seed(1); // Normal, then critical.
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(
        TARGET,
        ActorSetup {
            armor: 20,
            ..actor(TARGET_CTL, 100, 10, NEAR)
        }
    ));
    let other = ActorId(3);
    assert!(world.admit(other, actor(ControllerId(30), 100, 10, NEAR)));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
    );
    let follow_up = Intent::Attack { target: other };
    assert_eq!(
        world.submit(PLAYER_CTL, follow_up),
        Err(ActionError::CoolingDown)
    );
    world.advance(ATTACK_COOLDOWN).unwrap();
    assert!(world.submit(PLAYER_CTL, follow_up).is_ok());
    assert_eq!(world.health(other), Some(60));
    assert_eq!(world.health(TARGET), Some(100));
}

#[test]
fn delayed_projection_does_not_read_present_health() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 100, 20, NEAR)));
    assert!(world.admit(ActorId(3), actor(ControllerId(30), 100, 20, ORIGIN)));
    let first = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    let second = attack(&mut world, ControllerId(30), TARGET).unwrap();
    assert_eq!(world.health(TARGET), Some(50));
    let ActionOutcome::Attack(AttackOutcome::Applied(first)) = first else {
        panic!("expected damage");
    };
    let ActionOutcome::Attack(AttackOutcome::Applied(second)) = second else {
        panic!("expected damage");
    };
    assert_eq!(
        project_combat(&[first, second].concat()),
        [
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 70
            },
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 50
            },
        ]
    );
}

#[test]
fn projection_only_renders_defeat_from_its_authoritative_event() {
    let impact = CombatEvent::DamageApplied {
        source: PLAYER,
        target: TARGET,
        damage: 30,
        remaining_health: 0,
    };
    let dead = CombatEvent::Defeated { actor: TARGET };
    let expected_health = ClientUpdate::Health {
        actor: TARGET,
        remaining: 0,
    };
    let expected_dead = ClientUpdate::Defeated { actor: TARGET };
    assert!(project_combat(&[]).is_empty());
    assert_eq!(project_combat(&[impact]), [expected_health]);
    assert_eq!(
        project_combat(&[impact, dead]),
        [expected_health, expected_dead]
    );
    assert_eq!(
        project_combat(&[dead, impact]),
        [expected_dead, expected_health]
    );
}

#[test]
fn a_lethal_attack_publishes_final_health_before_defeat() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 13, 13, NEAR)));
    let hit = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    let ActionOutcome::Attack(AttackOutcome::Applied(events)) = hit else {
        panic!("expected damage");
    };
    assert_eq!(
        events,
        [
            CombatEvent::DamageApplied {
                source: PLAYER,
                target: TARGET,
                damage: 13,
                remaining_health: 0
            },
            CombatEvent::Defeated { actor: TARGET },
        ]
    );
    assert_eq!(
        project_combat(&events),
        [
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 0
            },
            ClientUpdate::Defeated { actor: TARGET },
        ]
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
}

#[test]
fn consumer_failure_does_not_reverse_the_committed_attack() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 20, 13, NEAR)));
    let hit = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    let ActionOutcome::Attack(AttackOutcome::Applied(events)) = hit else {
        panic!("expected damage");
    };
    fn deliver(_update: ClientUpdate) -> Result<(), &'static str> {
        Err("consumer closed")
    }
    assert_eq!(
        project_combat(&events).into_iter().try_for_each(deliver),
        Err("consumer closed")
    );
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
}
