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
        .flat_map(AttackOutcome::consequences)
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
    let death = lethal.consequences().nth(1).expect("missing defeat");
    assert!(matches!(
        death.fact(),
        CombatFact::Defeated { actor: TARGET }
    ));
    assert_eq!(
        project_combat(&[death]),
        [ClientUpdate::Defeated { actor: TARGET }]
    );
    assert_eq!(survived.consequences().count(), 1);
    assert_eq!(AttackOutcome::Blocked.consequences().count(), 0);
}

#[test]
fn a_lethal_attack_publishes_final_health_before_defeat() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 13, 13, NEAR))
        .unwrap();
    let ActionOutcome::Attack(hit) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected combat");
    };
    let events: Vec<_> = hit.consequences().collect();
    let facts: Vec<_> = events.iter().map(|event| event.fact()).collect();
    let [
        CombatFact::DamageApplied { attack: applied },
        CombatFact::Defeated { actor: TARGET },
    ] = facts.as_slice()
    else {
        panic!("expected damage then one defeat, got {events:?}");
    };
    assert_eq!(applied.damage().get(), 13);
    assert_eq!(applied.target_state(), PostHitState::Defeated);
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
    assert_eq!(AttackOutcome::Blocked.consequences().count(), 0);
}

#[test]
fn consumer_failure_does_not_reverse_the_committed_attack() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 20, 13, NEAR))
        .unwrap();
    let hit = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    let ActionOutcome::Attack(hit) = hit else {
        panic!("expected damage");
    };
    fn deliver(_update: ClientUpdate) -> Result<(), &'static str> {
        Err("consumer closed")
    }
    assert_eq!(
        project_combat(&hit.consequences().collect::<Vec<_>>())
            .into_iter()
            .try_for_each(deliver),
        Err("consumer closed")
    );
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
}
