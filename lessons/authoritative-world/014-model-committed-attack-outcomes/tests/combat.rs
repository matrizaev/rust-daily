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
    }
}

fn attack(
    world: &mut World,
    controller: ControllerId,
    target: ActorId,
) -> Result<AttackOutcome, ActionError> {
    world.submit(controller, Intent::Attack { target })
}

#[test]
fn rejected_attacks_leave_authoritative_state_unchanged() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world.admit(TARGET, actor(TARGET_CTL, 20, 13, FAR)).unwrap();

    for (controller, target, expected) in [
        (PLAYER_CTL, PLAYER, ActionError::SelfTarget),
        (PLAYER_CTL, TARGET, ActionError::OutOfRange),
        (
            ControllerId(99),
            TARGET,
            ActionError::UnknownController,
        ),
        (
            PLAYER_CTL,
            ActorId(99),
            ActionError::UnknownActor(ActorId(99)),
        ),
    ] {
        assert_eq!(attack(&mut world, controller, target), Err(expected));
        assert_eq!(world.health(PLAYER), Some(100));
        assert_eq!(world.health(TARGET), Some(20));
        assert_eq!(world.position(PLAYER), Some(ORIGIN));
        assert_eq!(world.position(TARGET), Some(FAR));
    }
}

#[test]
fn a_fully_absorbed_attack_is_successful_and_unchanged() {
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
        Ok(AttackOutcome::Blocked)
    );
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Alive(12.try_into().unwrap())));
}

#[test]
fn applied_damage_is_positive_capped_and_describes_committed_state() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 13, ORIGIN))
        .unwrap();
    world
        .admit(
            TARGET,
            ActorSetup {
                armor: 8,
                ..actor(TARGET_CTL, 7, 10, NEAR)
            },
        )
        .unwrap();

    let AttackOutcome::Applied(first) = attack(&mut world, PLAYER_CTL, TARGET).unwrap()
    else {
        panic!("expected a positive applied attack");
    };
    assert_eq!(first.source(), PLAYER);
    assert_eq!(first.target(), TARGET);
    assert_eq!(first.damage().get(), 5);
    assert_eq!(
        first.target_state(),
        PostHitState::Survived(2.try_into().unwrap())
    );
    assert_eq!(world.health(TARGET), Some(2));

    let AttackOutcome::Applied(lethal) = attack(&mut world, PLAYER_CTL, TARGET).unwrap()
    else {
        panic!("expected a capped lethal hit");
    };
    assert_eq!(lethal.damage().get(), 2);
    assert_eq!(lethal.target_state(), PostHitState::Defeated);
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead));
}

#[test]
fn nominal_damage_does_not_depend_on_authoritative_state() {
    assert_eq!(damage_amount(20, 7), 13);
    assert_eq!(damage_amount(5, 7), 0);
    assert_eq!(damage_amount(u16::MAX, 0), u16::MAX);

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

    let AttackOutcome::Applied(hit) = attack(&mut world, PLAYER_CTL, TARGET).unwrap()
    else {
        panic!("expected an applied attack");
    };
    assert_eq!(hit.damage().get(), damage_amount(20, 7));
    assert_eq!(world.health(TARGET), Some(67));
}

#[test]
fn defeated_participants_retain_their_rejection_meaning() {
    let mut world = World::default();
    world
        .admit(PLAYER, actor(PLAYER_CTL, 100, 20, ORIGIN))
        .unwrap();
    world
        .admit(TARGET, actor(TARGET_CTL, 5, 13, NEAR))
        .unwrap();

    assert!(attack(&mut world, PLAYER_CTL, TARGET).is_ok());
    assert_eq!(world.health(TARGET), Some(0));
    assert_eq!(
        attack(&mut world, PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
    assert_eq!(
        attack(&mut world, TARGET_CTL, PLAYER),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.health(TARGET), Some(0));
}
