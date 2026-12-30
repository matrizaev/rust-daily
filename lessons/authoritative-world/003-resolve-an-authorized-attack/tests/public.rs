use rust_daily_lesson::{
    ActionError, ActorId, ActorLife, ActorSetup, AdmissionError, ControllerId, World,
};

const PLAYER: ActorId = ActorId(1);
const TARGET: ActorId = ActorId(2);
const PLAYER_CTL: ControllerId = ControllerId(10);
const TARGET_CTL: ControllerId = ControllerId(20);
const UNASSIGNED: ControllerId = ControllerId(30);

fn actor(controller: ControllerId, health: u16, attack_power: u16) -> ActorSetup {
    ActorSetup {
        controller,
        health: health.try_into().unwrap(),
        attack_power,
    }
}

#[test]
fn duplicate_admission_never_replaces_an_actor_or_leaks_an_assignment() {
    let mut world = World::default();
    assert_eq!(world.health(PLAYER), None);
    world.admit(PLAYER, actor(PLAYER_CTL, 100, 20)).unwrap();
    assert_eq!(
        world.admit(PLAYER, actor(UNASSIGNED, 40, 99)),
        Err(AdmissionError::ActorAlreadyExists)
    );
    assert_eq!(
        world.admit(TARGET, actor(PLAYER_CTL, 30, 13)),
        Err(AdmissionError::ControllerAlreadyAssigned)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.health(TARGET), None);
    assert_eq!(
        world.submit_attack(UNASSIGNED, PLAYER),
        Err(ActionError::UnknownController)
    );
    world.admit(TARGET, actor(TARGET_CTL, 30, 13)).unwrap();
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive(30.try_into().unwrap()))
    );
}

#[test]
fn an_attack_uses_the_assigned_actors_power_and_saturates_at_zero() {
    let mut world = World::default();
    world.admit(PLAYER, actor(PLAYER_CTL, 100, 20)).unwrap();
    world.admit(TARGET, actor(TARGET_CTL, 30, 13)).unwrap();
    assert_eq!(
        world.submit_attack(UNASSIGNED, TARGET),
        Err(ActionError::UnknownController)
    );
    assert_eq!(
        world.submit_attack(PLAYER_CTL, ActorId(99)),
        Err(ActionError::UnknownActor(ActorId(99)))
    );
    assert_eq!(world.health(TARGET), Some(30));
    assert_eq!(world.submit_attack(TARGET_CTL, PLAYER), Ok(()));
    assert_eq!(world.health(PLAYER), Some(87));
    assert_eq!(world.submit_attack(PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(
        world.life_of(TARGET),
        Some(ActorLife::Alive(10.try_into().unwrap()))
    );
    assert_eq!(world.submit_attack(PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead));
    assert_eq!(world.health(TARGET), Some(0));
}

#[test]
fn self_attacks_and_defeated_participants_are_rejected_without_mutation() {
    let mut world = World::default();
    world.admit(PLAYER, actor(PLAYER_CTL, 100, 20)).unwrap();
    world.admit(TARGET, actor(TARGET_CTL, 20, 13)).unwrap();
    assert_eq!(
        world.submit_attack(PLAYER_CTL, PLAYER),
        Err(ActionError::SelfTarget)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.health(TARGET), Some(20));

    assert_eq!(world.submit_attack(PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(
        world.submit_attack(TARGET_CTL, PLAYER),
        Err(ActionError::ActorDefeated)
    );
    assert_eq!(
        world.submit_attack(PLAYER_CTL, TARGET),
        Err(ActionError::TargetDefeated)
    );
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.life_of(TARGET), Some(ActorLife::Dead));
    assert_eq!(world.health(TARGET), Some(0));
}

#[test]
fn zero_power_preserves_both_actors() {
    let mut world = World::default();
    world.admit(PLAYER, actor(PLAYER_CTL, 30, 0)).unwrap();
    world.admit(TARGET, actor(TARGET_CTL, 1, 10)).unwrap();
    assert_eq!(world.submit_attack(PLAYER_CTL, TARGET), Ok(()));
    assert_eq!(world.health(TARGET), Some(1));
    assert_eq!(world.health(PLAYER), Some(30));
}
