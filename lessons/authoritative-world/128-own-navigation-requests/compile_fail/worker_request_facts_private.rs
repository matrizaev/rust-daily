use rust_daily_lesson::{ActorId, Position, RouteRequest};
fn main() {
    let _ = RouteRequest {
        actor: ActorId(1),
        origin: Position { x: 0, y: 0 },
        destination: Position { x: 3, y: 0 },
    };
}
