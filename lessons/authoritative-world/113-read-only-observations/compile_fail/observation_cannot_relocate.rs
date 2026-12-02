use rust_daily_lesson::{Observation, Position};
fn try_move(observation: &mut Observation) {
    observation.own.relocate(Position { x: 0, y: 0 });
}
fn main() {}
