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
                    controller,
                    position: Position { x: if id == attacker { 0 } else { 1 }, y: 0 },
                    health: NonZeroU16::new(100).unwrap(),
                    attack_power: 20,
                    armor: 0,
                    exposed: false,
                    potential_drop: None,
                },
            )
            .unwrap();
    }
    let attack = Intent::Attack { target };
    assert!(world.submit(controller, attack).is_ok());
    assert_eq!(world.health(target), Some(80));
    assert_eq!(
        world.submit(controller, attack),
        Err(ActionError::CoolingDown)
    );
    assert_eq!(world.health(target), Some(80));
    world
        .advance(ATTACK_COOLDOWN - Duration::from_nanos(1))
        .unwrap();
    assert_eq!(
        world.submit(controller, attack),
        Err(ActionError::CoolingDown)
    );
    assert_eq!(world.health(target), Some(80));
    world.advance(Duration::from_nanos(1)).unwrap();
    assert!(world.submit(controller, attack).is_ok());
    assert_eq!(world.health(target), Some(60));
}
