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
fn duplicate_admission_preserves_the_live_actor() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(!world.admit(PLAYER, actor(TARGET_CTL, 40, 15, FAR)));
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.position(PLAYER), Some(ORIGIN));
}

#[test]
fn assigned_actor_powers_the_hit_and_unassigned_controller_cannot_attack() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 80, 13, NEAR)));
    assert!(!world.admit(ActorId(3), actor(TARGET_CTL, 30, 99, NEAR)));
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
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(TARGET, actor(TARGET_CTL, 20, 10, NEAR)));
    assert_eq!(
        relocate(&mut world, ControllerId(99), FAR),
        Err(ActionError::UnknownController)
    );
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(
        relocate(&mut world, TARGET_CTL, FAR),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.position(TARGET), Some(NEAR));
    assert!(relocate(&mut world, PLAYER_CTL, FAR).is_ok());
    assert_eq!(world.position(PLAYER), Some(FAR));
}

#[test]
fn loot_is_an_independent_authorized_transfer() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(
        TARGET,
        ActorSetup {
            drop: Some(Item::Hide),
            ..actor(TARGET_CTL, 20, 13, NEAR)
        }
    ));
    assert_eq!(
        world.collect_loot(PLAYER_CTL, TARGET),
        Err(LootError::TargetAlive)
    );
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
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
    fn simulate(order: [u32; 4]) -> (Vec<ActionReport>, Option<u16>) {
        let mut world = World::default();
        for id in order {
            let health = if id == 9 { 35 } else { 100 };
            assert!(world.admit(ActorId(id), actor(ControllerId(id), health, 20, ORIGIN)));
        }
        for id in order.into_iter().filter(|&id| id != 9) {
            world
                .set_autonomous_target(ControllerId(id), ActorId(9))
                .unwrap();
        }
        let reports = world.run_autonomous();
        (reports, world.health(ActorId(9)))
    }
    let (reports, remaining) = simulate([9, 3, 2, 1]);
    assert_eq!(
        reports
            .iter()
            .map(|report| report.controller)
            .collect::<Vec<_>>(),
        [ControllerId(1), ControllerId(2)]
    );
    assert!(reports.iter().all(|report| report.outcome.is_ok()));
    assert_eq!(remaining, Some(0));
    for order in [[1, 2, 3, 9], [3, 2, 1, 9], [2, 1, 9, 3], [9, 1, 3, 2]] {
        assert_eq!(simulate(order), (reports.clone(), remaining));
    }
}

#[test]
fn only_the_own_actor_view_reports_exact_health_and_inventory_count() {
    let mut world = World::default();
    assert!(world.admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN)));
    assert!(world.admit(
        TARGET,
        ActorSetup {
            drop: Some(Item::IronOre),
            ..actor(TARGET_CTL, 17, 13, NEAR)
        }
    ));
    assert_eq!(world.observe(TARGET_CTL, PLAYER).unwrap().own.health, 17);
    assert!(world.observe(PLAYER_CTL, TARGET).unwrap().target.alive);
    attack(&mut world, PLAYER_CTL, TARGET).unwrap();
    world.collect_loot(PLAYER_CTL, TARGET).unwrap();
    let observer = world.observe(PLAYER_CTL, TARGET).unwrap();
    assert_eq!(observer.own.inventory_items, 1);
    assert!(!observer.target.alive);
}
