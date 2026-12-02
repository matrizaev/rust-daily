use rust_daily_lesson::{ActorId, ControllerId, World};

fn main() {
    let _ = World::default().player_attack(ControllerId(1), ActorId(2));
}
