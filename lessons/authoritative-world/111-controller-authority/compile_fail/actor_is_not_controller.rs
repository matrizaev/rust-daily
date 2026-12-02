use rust_daily_lesson::{ActorId, World};
fn main() {
    let _ = World::default().player_attack(ActorId(1), ActorId(2));
}
