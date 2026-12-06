use rust_daily_lesson::{ActorId, Intent, World};

fn main() {
    let _ = World::default().execute_intent(
        ActorId(1),
        Intent::Attack {
            target: ActorId(2),
        },
    );
}
