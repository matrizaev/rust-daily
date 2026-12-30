use rust_daily_lesson::RegisterUserCommand;

fn main() {
    let value = RegisterUserCommand::new("ada@example.com".parse().unwrap(), "Ada");
    let _ = value.display_name;
}
