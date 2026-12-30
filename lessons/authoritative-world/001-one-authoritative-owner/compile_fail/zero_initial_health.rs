use rust_daily_lesson::{ActorId, World};

fn main() {
    let mut world = World::default();
    world.admit(ActorId(1), 0);
}
