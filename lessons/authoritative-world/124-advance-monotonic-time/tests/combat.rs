use rust_daily_lesson::*;
use std::time::Duration;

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
fn attack_eligibility_uses_current_living_participants_and_range() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world.admit(TARGET, actor(TARGET_CTL, 20, 13, FAR)).unwrap();
    assert_eq!(
        attack(&mut world, PLAYER_CTL, PLAYER),
        Err(ActionError::SelfTarget)
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::OutOfRange)
    );
    assert_eq!(world.health(TARGET), Some(20));
    assert!(relocate(&mut world, TARGET_CTL, NEAR).is_ok());
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
    assert_eq!(
        attack(&mut world, TARGET_CTL, PLAYER),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.health(PLAYER), Some(100));
}

#[test]
fn rejection_block_and_capped_damage_are_distinct() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                armor: 20,
                ..actor(TARGET_CTL, 12, 13, NEAR)
            },
        )
        .unwrap();
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
    );
    assert_eq!(world.health(TARGET), Some(12));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, PLAYER),
        Err(ActionError::SelfTarget)
    );
    world
        .admit(ActorId(3), actor(ControllerId(30), 12, 25, ORIGIN))
        .unwrap();
    for (amount, target_state) in [
        (5, PostHitState::Survived(7.try_into().unwrap())),
        (5, PostHitState::Survived(2.try_into().unwrap())),
        (2, PostHitState::Defeated),
    ] {
        let ActionOutcome::Attack(AttackOutcome::Applied(hit)) =
            attack(&mut world, ControllerId(30), TARGET).unwrap()
        else {
            panic!("expected an applied attack");
        };
        assert_eq!(hit.source(), ActorId(3));
        assert_eq!(hit.target(), TARGET);
        assert_eq!(hit.damage().get(), amount);
        assert_eq!(hit.target_state(), target_state);
        world.advance(ATTACK_COOLDOWN).unwrap();
    }
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead { loot: None }));
}

#[test]
fn exposure_adds_half_only_after_armor_and_cannot_wrap() {
    for (power, armor, expected) in [(21, 8, 19), (10, 20, 0), (u16::MAX, 0, u16::MAX)] {
        assert_eq!(
            damage_amount(DamageFacts {
                power,
                armor,
                exposed: true
            }),
            expected
        );
    }
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 21, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                armor: 8,
                exposed: true,
                ..actor(TARGET_CTL, 80, 13, NEAR)
            },
        )
        .unwrap();
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(world.health(TARGET), Some(61));
}

#[test]
fn a_cooldown_is_ready_at_the_exact_deadline_but_not_one_nanosecond_before() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
        .unwrap();
    let start = Duration::from_nanos(67);
    let hit = Intent::Attack { target: TARGET };
    world.advance(start).unwrap();
    assert!(world.submit(PLAYER_CTL, hit).is_ok());
    world
        .advance(ATTACK_COOLDOWN - Duration::from_nanos(1))
        .unwrap();
    assert_eq!(world.submit(PLAYER_CTL, hit), Err(ActionError::CoolingDown));
    world.advance(Duration::from_nanos(1)).unwrap();
    assert!(world.submit(PLAYER_CTL, hit).is_ok());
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
