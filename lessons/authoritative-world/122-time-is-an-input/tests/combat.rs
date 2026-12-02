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
    world.set_time(Duration::ZERO);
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
        world.set_time(world.now() + ATTACK_COOLDOWN);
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
    world.set_time(Duration::ZERO);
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
fn ordinary_submit_returns_applied_facts_without_a_listener() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 30, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
        .unwrap();
    let ActionOutcome::Attack(outcome) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected an attack");
    };
    let CombatFact::DamageApplied { attack: hit } = outcome
        .damage_consequence()
        .expect("expected a damage fact")
        .fact();
    assert_eq!(hit.source(), PLAYER);
    assert_eq!(hit.target(), TARGET);
    assert_eq!(hit.damage().get(), 30);
    assert_eq!(
        hit.target_state(),
        PostHitState::Survived(50.try_into().unwrap())
    );
    assert_eq!(AttackOutcome::Blocked.damage_consequence(), None);
}

#[test]
fn clock_starts_at_zero_and_combat_uses_the_supplied_timestamp() {
    let mut world = World::default();
    assert_eq!(world.now(), Duration::ZERO);
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR))
        .unwrap();
    world.set_time(Duration::from_secs(10));
    assert_eq!(world.now(), Duration::from_secs(10));
    let intent = Intent::Attack { target: TARGET };
    assert!(world.submit(PLAYER_CTL, intent).is_ok());
    world.set_time(Duration::from_secs(11));
    assert_eq!(
        world.submit(PLAYER_CTL, intent),
        Err(ActionError::CoolingDown)
    );
    world.set_time(Duration::from_secs(12));
    assert!(world.submit(PLAYER_CTL, intent).is_ok());
}
