use rust_daily_lesson::{
    application::{RegisterUserError, register_user},
    EmailAddress, RegisterUserCommand,
    infrastructure::InMemoryUserRepository,
};

#[actix_rt::test]
async fn repository_rejects_duplicate_registration() {
    let repository = InMemoryUserRepository::new();
    let command = || RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");

    assert!(register_user(&repository, command()).await.is_ok());
    assert_eq!(
        register_user(&repository, command()).await,
        Err(RegisterUserError::DuplicateEmail)
    );
    assert_eq!(repository.len().await, 1);
}

#[actix_rt::test]
async fn concurrent_saves_reserve_a_single_email() {
    use rust_daily_lesson::application::{NewUser, UserRepository, RepositoryError};
    let repo = InMemoryUserRepository::new();
    let user = || NewUser::from_command(RegisterUserCommand::new("ada@example.com".parse().unwrap(), "Ada"));
    let (first, second) = tokio::join!(repo.save(user()), repo.save(user()));
    assert!(matches!((first, second), (Ok(_), Err(RepositoryError::Conflict)) | (Err(RepositoryError::Conflict), Ok(_))));
    assert_eq!(repo.len().await, 1);
}
