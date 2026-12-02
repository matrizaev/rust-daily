use std::num::NonZeroU16;

use rust_daily_lesson::{ActorId, AdmissionError, World};

const PLAYER: ActorId = ActorId(1);
const CREATURE: ActorId = ActorId(2);

#[test]
fn world_starts_empty_and_can_hold_multiple_actors() {
    let mut world = World::default();
    assert_eq!(world.health(PLAYER), None);
    world.admit(PLAYER, NonZeroU16::new(100).unwrap()).unwrap();
    world.admit(CREATURE, NonZeroU16::new(50).unwrap()).unwrap();
    assert_eq!(world.health(PLAYER), Some(100));
    assert_eq!(world.health(CREATURE), Some(50));
    assert_eq!(world.health(ActorId(3)), None);
}

#[test]
fn duplicate_admission_preserves_the_original_actor() {
    let mut world = World::default();
    world.admit(PLAYER, NonZeroU16::new(100).unwrap()).unwrap();
    assert_eq!(
        world.admit(PLAYER, NonZeroU16::new(40).unwrap()),
        Err(AdmissionError::ActorAlreadyExists)
    );
    assert_eq!(world.health(PLAYER), Some(100));
}
