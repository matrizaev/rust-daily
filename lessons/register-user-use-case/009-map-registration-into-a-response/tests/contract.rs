use rust_daily_lesson::{
    EmailAddress, RegisterUserCommand, RegisterUserDto,
    adapters::handle_register_user,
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
        tokio::time::sleep(Duration::from_millis(1250)).await;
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
async fn adapter_maps_success_and_duplicate_to_http_status_values() {
    let repository = InMemoryUserRepository::new();
    let request = || RegisterUserDto {
        email: Some("ada@example.com".to_owned()),
        display_name: Some("Ada".to_owned()),
    };

    let created = handle_register_user(&repository, request()).await;
    let duplicate = handle_register_user(&repository, request()).await;

    assert_eq!((created.status, created.body.as_str()), (201, "1"));
    assert_eq!(
        (duplicate.status, duplicate.body.as_str()),
        (409, "registration failed")
    );
    let invalid = handle_register_user(
        &repository,
        RegisterUserDto {
            email: None,
            ..request()
        },
    )
    .await;
    assert_eq!(
        (invalid.status, invalid.body.as_str()),
        (400, "invalid registration")
    );
}

#[actix_rt::test]
async fn adapter_limits_the_service_call() {
    let result = handle_register_user(
        &SlowRepository,
        RegisterUserDto {
            email: Some("a@b".into()),
            display_name: Some("Ada".into()),
        },
    )
    .await;
    assert_eq!(
        (result.status, result.body.as_str()),
        (504, "registration failed")
    );
}
