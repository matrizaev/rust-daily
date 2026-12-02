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
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 20, 13, FAR)));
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
    world.set_time(Duration::ZERO);
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(
        TARGET,
        ActorSetup {
            armor: 20,
            ..actor(TARGET_CTL, 12, 13, NEAR)
        }
    ));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
    );
    assert_eq!(world.health(TARGET), Some(12));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, PLAYER),
        Err(ActionError::SelfTarget)
    );
    assert!(world.admit(ActorId(3), actor(ControllerId(30), 12, 25, ORIGIN)));
    assert_eq!(
        attack(&mut world, ControllerId(30), TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Applied(
            CombatEvent::DamageApplied {
                source: ActorId(3),
                target: TARGET,
                damage: 5
            }
        )))
    );
    world.set_time(ATTACK_COOLDOWN * 1);
    assert_eq!(
        attack(&mut world, ControllerId(30), TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Applied(
            CombatEvent::DamageApplied {
                source: ActorId(3),
                target: TARGET,
                damage: 5
            }
        )))
    );
    world.set_time(ATTACK_COOLDOWN * 2);
    assert_eq!(
        attack(&mut world, ControllerId(30), TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Applied(
            CombatEvent::DamageApplied {
                source: ActorId(3),
                target: TARGET,
                damage: 2
            }
        )))
    );
    assert_eq!(world.health(TARGET), Some(0));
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
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 21, ORIGIN)));
    assert!(world.admit(
        TARGET,
        ActorSetup {
            armor: 8,
            exposed: true,
            ..actor(TARGET_CTL, 80, 13, NEAR)
        }
    ));
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(world.health(TARGET), Some(61));
}

#[test]
fn ordinary_submit_returns_applied_facts_without_a_listener() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    let outcome = attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        outcome,
        ActionOutcome::Attack(AttackOutcome::Applied(CombatEvent::DamageApplied {
            source: PLAYER,
            target: TARGET,
            damage: 20
        }))
    );
    assert_eq!(world.health(TARGET), Some(60));
}

#[test]
fn clock_starts_at_zero_and_combat_uses_the_supplied_timestamp() {
    let mut world = World::default();
    assert_eq!(world.now(), Duration::ZERO);
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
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
