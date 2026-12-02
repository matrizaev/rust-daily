use crate::ControlMode;
use std::num::NonZeroU16;
use std::time::Duration;

use crate::{
    ATTACK_COOLDOWN, ActionError, ActorId, ActorSetup, ControllerId, Intent, Position, World,
};

#[test]
fn a_second_attack_waits_for_the_first_attacks_cooldown() {
    let mut world = World::default();
    let attacker = ActorId(1);
    let target = ActorId(2);
    let controller = ControllerId(1);
    for (id, controller) in [(attacker, controller), (target, ControllerId(2))] {
        world
            .admit(
                id,
                ActorSetup {
                    mode: ControlMode::External,
                    controller,
                    position: Position { x: 0, y: 0 },
                    health: NonZeroU16::new(100).unwrap(),
                    attack_power: 20,
                    armor: 0,
                    exposed: false,
                    potential_drop: None,
                },
            )
            .unwrap();
    }
    let cooldown = super::Cooldown::after_attack(world.now()).unwrap();
    world.actors.get_mut(&attacker).unwrap().cooldown = cooldown;
    let attack = Intent::Attack { target };
    assert_eq!(
        world.submit(controller, attack),
        Err(ActionError::CoolingDown)
    );
    assert_eq!(world.health(target), Some(100));
    world
        .advance(ATTACK_COOLDOWN - Duration::from_nanos(1))
        .unwrap();
    assert_eq!(
        world.submit(controller, attack),
        Err(ActionError::CoolingDown)
    );
    world.advance(Duration::from_nanos(1)).unwrap();
    assert!(world.submit(controller, attack).is_ok());
    assert_eq!(world.health(target), Some(80));
}

#[test]
fn rejected_preparation_preserves_installed_random_state() {
    let mut world = World::with_roll_seed(8);
    for id in [1, 2] {
        world
            .admit(
                ActorId(id),
                ActorSetup {
                    mode: ControlMode::External,
                    controller: ControllerId(id),
                    position: Position { x: 0, y: 0 },
                    health: NonZeroU16::new(100).unwrap(),
                    attack_power: 20,
                    armor: 0,
                    exposed: false,
                    potential_drop: None,
                },
            )
            .unwrap();
    }
    world.advance(Duration::MAX).unwrap();
    let before = world.rolls.0;
    let intent = Intent::Attack { target: ActorId(2) };
    assert_eq!(
        world.submit(ControllerId(1), intent),
        Err(ActionError::ClockOverflow)
    );
    assert_eq!(world.health(ActorId(2)), Some(100));
    assert_eq!(world.rolls.0, before);
}
