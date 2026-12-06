use rust_daily_lesson::{ActorId, World};

fn main() {
    let _ = World::default().attack(ActorId(1), ActorId(2));
}
