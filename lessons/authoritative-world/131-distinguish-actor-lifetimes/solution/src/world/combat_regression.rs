use crate::ControlMode;
use std::num::NonZeroU16;
use std::time::Duration;

use super::{ActionError, World};
use crate::{ActorId, ActorSetup, ControllerId, Intent, Position};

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
