use std::time::Duration;

use rust_daily_lesson::*;

const PLAYER: ActorId = ActorId(1);
const TARGET: ActorId = ActorId(2);
const PLAYER_CTL: ControllerId = ControllerId(10);
const TARGET_CTL: ControllerId = ControllerId(20);
const ORIGIN: Position = Position { x: 0, y: 0 };
const NEAR: Position = Position { x: 1, y: 0 };
const FAR: Position = Position { x: 5, y: 0 };

fn setup(
    controller: ControllerId,
    position: Position,
    health: u16,
    attack_power: u16,
) -> ActorSetup {
    ActorSetup {
        mode: ControlMode::External,
        controller,
        position,
        health: health.try_into().unwrap(),
        attack_power,
        armor: 0,
        exposed: false,
        potential_drop: None,
    }
}

fn pair(target: ActorSetup) -> World {
    let mut world = World::default();
    world
        .admit(PLAYER, setup(PLAYER_CTL, ORIGIN, 100, 20))
        .unwrap();
    world.admit(TARGET, target).unwrap();
    world
}

fn attack(
    world: &mut World,
    controller: ControllerId,
    target: ActorId,
) -> Result<ActionOutcome, ActionError> {
    world.submit(controller, Intent::Attack { target })
}

fn move_to(
    world: &mut World,
    controller: ControllerId,
    destination: Position,
) -> Result<ActionOutcome, ActionError> {
    world.submit(controller, Intent::Move { destination })
}

#[test]
fn admission_and_requests_stay_bound_to_the_right_actor() {
    let target = setup(TARGET_CTL, NEAR, 80, 13);
    let mut world = pair(target);
    assert_eq!(
        world.admit(PLAYER, setup(ControllerId(99), FAR, 1, 99)),
        Err(AdmissionError::ActorAlreadyExists)
    );
    assert_eq!(
        world.admit(ActorId(99), target),
        Err(AdmissionError::ControllerAlreadyAssigned)
    );
    assert_eq!(
        attack(&mut world, ControllerId(99), PLAYER),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, ActorId(99)),
        Err(ActionError::UnknownActor(ActorId(99)))
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, PLAYER),
        Err(ActionError::SelfTarget)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    attack(&mut world, TARGET_CTL, PLAYER).unwrap();
    assert_eq!(world.health(PLAYER), Some(87));
}

#[test]
fn observation_is_scoped_and_does_not_follow_relocation() {
    let mut world = pair(setup(TARGET_CTL, NEAR, 80, 13));
    let observation = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        observation.own.life,
        ObservedLife::Alive(100.try_into().unwrap())
    );
    assert_eq!(observation.own.inventory_items, 0);
    assert_eq!(observation.target.liveness, Liveness::Alive);
    assert_eq!(
        decide_attack(&observation),
        Some(Intent::Attack { target: TARGET })
    );
    move_to(&mut world, TARGET_CTL, FAR).unwrap();
    assert_eq!(observation.target.position, NEAR);
    assert_eq!(world.health(TARGET), Some(80));
    assert_eq!(
        decide_attack(&world.observe(PLAYER_CTL, TARGET).unwrap()),
        None
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::OutOfRange)
    );
}

#[test]
fn armor_then_exposure_then_critical_compose_without_wrap() {
    let facts = DamageFacts {
        power: 21,
        armor: 8,
        exposed: true,
    };
    assert_eq!(damage_amount(facts, AttackRoll::Normal), 19);
    assert_eq!(damage_amount(facts, AttackRoll::Critical), 38);
    let high = DamageFacts {
        power: u16::MAX,
        armor: 0,
        exposed: true,
    };
    assert_eq!(damage_amount(high, AttackRoll::Critical), u16::MAX);
}

#[test]
fn blocked_attacks_spend_the_roll_and_cooldown() {
    let mut world = World::with_roll_seed(1); // Normal, then critical.
    world
        .admit(PLAYER, setup(PLAYER_CTL, ORIGIN, 100, 20))
        .unwrap();
    let armored = ActorSetup {
        armor: 20,
        ..setup(TARGET_CTL, NEAR, 100, 13)
    };
    world.admit(TARGET, armored).unwrap();
    let other = ActorId(3);
    world
        .admit(other, setup(ControllerId(30), NEAR, 100, 13))
        .unwrap();
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Ok(ActionOutcome::Attack(AttackOutcome::Blocked))
    );
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive {
            health: 100.try_into().unwrap(),
            potential_drop: None
        })
    );
    assert_eq!(
        attack(&mut world, PLAYER_CTL, other),
        Err(ActionError::CoolingDown)
    );
    world.advance(ATTACK_COOLDOWN).unwrap();
    attack(&mut world, PLAYER_CTL, other).unwrap();
    assert_eq!(world.health(other), Some(60));
}

#[test]
fn loot_commit_is_independent_from_defeat_and_transfers_an_item_once() {
    let mut world = pair(ActorSetup {
        potential_drop: Some(Item::Hide),
        ..setup(TARGET_CTL, NEAR, 31, 13)
    });
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::TargetAlive)
    );
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive {
            health: 31.try_into().unwrap(),
            potential_drop: Some(Item::Hide)
        })
    );
    attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive {
            health: 11.try_into().unwrap(),
            potential_drop: Some(Item::Hide)
        })
    );
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::TargetAlive)
    );
    world.advance(ATTACK_COOLDOWN).unwrap();
    attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Dead {
            loot: Some(Item::Hide)
        })
    );
    assert_eq!(
        attack(&mut world, TARGET_CTL, PLAYER),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(
        move_to(&mut world, TARGET_CTL, FAR),
        Err(ActionError::ActorDefeated)
    );
    move_to(&mut world, PLAYER_CTL, FAR).unwrap();
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::OutOfRange)
    );
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Dead {
            loot: Some(Item::Hide)
        })
    );
    move_to(&mut world, PLAYER_CTL, ORIGIN).unwrap();
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET).unwrap().item,
        Item::Hide
    );
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::NoLoot)
    );
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead { loot: None }));
    assert_eq!(
        world
            .observe(PLAYER_CTL, TARGET)
            .unwrap()
            .own
            .inventory_items,
        1
    );
}

#[test]
fn projection_preserves_historical_health_and_orders_defeat_last() {
    let mut world = pair(setup(TARGET_CTL, NEAR, 31, 13));
    let ActionOutcome::Attack(first) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected combat");
    };
    world.advance(ATTACK_COOLDOWN).unwrap();
    let ActionOutcome::Attack(second) = attack(&mut world, PLAYER_CTL, TARGET).unwrap() else {
        panic!("expected combat");
    };
    let AttackOutcome::Applied(hit) = second else {
        panic!("expected damage");
    };
    assert_eq!(hit.damage().get(), 11);
    assert_eq!(hit.target_state(), PostHitState::Defeated);
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
    world.remove(TARGET).unwrap();
    let events: Vec<_> = first.consequences().chain(second.consequences()).collect();
    assert_eq!(
        project_combat(&events),
        [
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 11
            },
            ClientUpdate::Health {
                actor: TARGET,
                remaining: 0
            },
            ClientUpdate::Defeated { actor: TARGET },
        ]
    );
    assert_eq!(project_combat(&events[..2]).len(), 2); // Damage snapshots never add a defeat notification.
    assert_eq!(AttackOutcome::Blocked.consequences().count(), 0);
}

#[test]
fn clock_overflow_preserves_the_last_time() {
    let mut world = World::default();
    world.advance(Duration::from_secs(1)).unwrap();
    assert_eq!(world.advance(Duration::MAX), Err(ClockOverflow));
    assert_eq!(world.now(), Duration::from_secs(1));
}
