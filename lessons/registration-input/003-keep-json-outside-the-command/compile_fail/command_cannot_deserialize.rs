use rust_daily_lesson::RegisterUserCommand;

fn main() {
    let _ = serde_json::from_str::<RegisterUserCommand>("{}");
}
