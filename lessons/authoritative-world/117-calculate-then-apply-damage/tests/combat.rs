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
    }
}
fn attack(world: &mut World, controller: ControllerId, target: ActorId) -> Result<(), ActionError> {
    world.submit(controller, Intent::Attack { target })
}

#[test]
fn world_applies_hits_and_handles_missing_targets() {
    let mut world = World::default();
    world
        .admit(TARGET, actor(TARGET_CTL, 30, 10, NEAR))
        .unwrap();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    assert_eq!(attack(&mut world, PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(world.health(TARGET), Some(10));
    assert_eq!(attack(&mut world, PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, ActorId(99)),
        Err(ActionError::UnknownActor(ActorId(99)))
    );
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
    assert!(world.submit_move(TARGET_CTL, NEAR).is_ok());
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
fn armor_calculation_is_pure_and_shared_by_the_attack() {
    assert_eq!(damage_amount(20, 7), 13);
    assert_eq!(damage_amount(5, 7), 0);
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                armor: 7,
                ..actor(TARGET_CTL, 80, 13, NEAR)
            },
        )
        .unwrap();
    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(world.health(TARGET), Some(67));
}
