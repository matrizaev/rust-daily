use rust_daily_lesson::{ActorId, Position, World};

fn main() {
    let _ = World::default().move_actor(ActorId(1), Position { x: 1, y: 0 });
}
