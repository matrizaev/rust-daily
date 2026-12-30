use rust_daily_lesson::RegisterUserCommand;

fn main() {
    let _ = RegisterUserCommand {
        email: "ada@example.com".parse().unwrap(),
        display_name: String::from("Ada"),
    };
}
