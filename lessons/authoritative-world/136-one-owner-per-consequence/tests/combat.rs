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

#[test]
fn a_legal_blocked_attack_spends_a_roll_and_starts_the_cooldown() {
    let mut world = World::with_roll_seed(1); // Normal, then critical.
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                armor: 20,
                ..actor(TARGET_CTL, 100, 10, NEAR)
            },
        )
        .unwrap();
    let other = ActorId(3);
    world
        .admit(other, actor(ControllerId(30), 100, 10, NEAR))
        .unwrap();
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
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive {
            health: 100.try_into().unwrap(),
            potential_drop: None
        })
    );
}

#[test]
fn delayed_projection_does_not_read_present_health() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 100, 20, NEAR))
        .unwrap();
    let hit = Intent::Attack { target: TARGET };
    let ActionOutcome::Attack(first) = world.submit(PLAYER_CTL, hit).unwrap() else {
        panic!("expected combat");
    };
    world.advance(ATTACK_COOLDOWN).unwrap();
    let ActionOutcome::Attack(second) = world.submit(PLAYER_CTL, hit).unwrap() else {
        panic!("expected combat");
    };
    assert_eq!(world.health(TARGET), Some(40));
    let events: Vec<_> = [first, second]
        .into_iter()
        .flat_map(AttackOutcome::damage_consequence)
        .collect();
    assert_eq!(
        project_combat(&events),
        [
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 70
            },
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 40
            },
        ]
    );
}

#[test]
fn projection_only_renders_defeat_from_its_authoritative_event() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 31, 20, NEAR))
        .unwrap();
    let ActionOutcome::Attack(survived) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected combat");
    };
    world.advance(ATTACK_COOLDOWN).unwrap();
    let ActionOutcome::Attack(lethal) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected combat");
    };
    assert_eq!(world.health(TARGET), Some(0));
    let death = lethal.defeat_consequence().expect("missing defeat");
    assert!(matches!(
        death.fact(),
        CombatFact::Defeated { actor: TARGET }
    ));
    let damage = lethal.damage_consequence().expect("missing damage");
    let health = ClientUpdate::Health {
        actor: TARGET,
        remaining: 0,
    };
    let defeated = ClientUpdate::Defeated { actor: TARGET };
    assert_eq!(project_combat(&[damage, death]), [health, defeated]);
    assert_eq!(project_combat(&[damage]), [health]);
    assert_eq!(project_combat(&[death]), [defeated]);
    assert_eq!(survived.defeat_consequence(), None);
    assert_eq!(AttackOutcome::Blocked.defeat_consequence(), None);
}
