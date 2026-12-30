use rust_daily_lesson::{
    EmailAddress, RegisterUserCommand,
    application::{
        NewUser, RegisterUserError, RepositoryError, UserId, UserRepository,
        register_user_with_timeout,
    },
    infrastructure::InMemoryUserRepository,
};
use std::time::Duration;

struct SlowRepository;

impl UserRepository for SlowRepository {
    async fn email_exists(&self, _email: &str) -> Result<bool, RepositoryError> {
        tokio::time::sleep(Duration::from_millis(50)).await;
        Ok(false)
    }

    async fn save(&self, _user: NewUser) -> Result<UserId, RepositoryError> {
        Ok(UserId::new(1))
    }
}

#[actix_rt::test]
async fn timeout_policy_maps_elapsed_work_to_timed_out() {
    let command =
        RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");

    let result =
        register_user_with_timeout(&SlowRepository, command, Duration::from_millis(1)).await;

    assert_eq!(result, Err(RegisterUserError::TimedOut));
}

#[actix_rt::test]
async fn completed_registration_keeps_success_and_rejection() {
    let repo = InMemoryUserRepository::new();
    let command =
        || RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");
    let limit = Duration::from_secs(1);
    assert_eq!(
        register_user_with_timeout(&repo, command(), limit).await,
        Ok(UserId::new(1))
    );
    assert_eq!(
        register_user_with_timeout(&repo, command(), limit).await,
        Err(RegisterUserError::DuplicateEmail)
    );
}
