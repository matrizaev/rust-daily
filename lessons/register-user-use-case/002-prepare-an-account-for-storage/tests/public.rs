use rust_daily_lesson::application::{NewUser, UserId};
use rust_daily_lesson::{EmailAddress, RegisterUserCommand};

#[test]
fn new_user_is_built_from_domain_command() {
    let command =
        RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");
    let email = command.email().as_str().as_ptr();
    let name = command.display_name().as_ptr();
    let user = NewUser::from_command(command);
    let borrowed_email: &str = user.email();
    let borrowed_name: &str = user.display_name();
    assert_eq!(borrowed_email.as_ptr(), email);
    assert_eq!(borrowed_name.as_ptr(), name);

    assert_eq!(user.email(), "ada@example.com");
    assert_eq!(user.display_name(), "Ada");
    fn check_id<T: std::fmt::Debug + Copy + Eq + std::hash::Hash>() {}
    check_id::<UserId>();
    assert_eq!(UserId::new(7).value(), 7);
    assert_eq!(UserId::new(u64::MAX).value(), u64::MAX);
}
