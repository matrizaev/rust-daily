use rust_daily_lesson::{
    EmailAddress, RegisterUserCommand,
    application::{NewUser, RepositoryError, UserId, UserRepository, register_user},
};

struct AvailableRepository;

impl UserRepository for AvailableRepository {
    async fn email_exists(&self, _email: &str) -> Result<bool, RepositoryError> {
        Ok(false)
    }

    async fn save(&self, _user: NewUser) -> Result<UserId, RepositoryError> {
        Ok(UserId::new(42))
    }
}

#[actix_rt::test]
async fn registers_user_through_async_port() {
    let command =
        RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");

    assert_eq!(
        register_user(&AvailableRepository, command).await,
        Ok(UserId::new(42))
    );
}

#[actix_rt::test]
async fn duplicate_and_storage_failures_remain_distinct() {
    use rust_daily_lesson::application::RegisterUserError;
    use std::error::Error;

    struct Repository {
        lookup: Result<bool, RepositoryError>,
        save_failure: Option<RepositoryError>,
    }

    impl UserRepository for Repository {
        async fn email_exists(&self, email: &str) -> Result<bool, RepositoryError> {
            assert_eq!(email, "ada@example.com");
            self.lookup
        }

        async fn save(&self, user: NewUser) -> Result<UserId, RepositoryError> {
            assert_eq!(user.email(), "ada@example.com");
            Err(self
                .save_failure
                .expect("a rejected lookup must stop before saving"))
        }
    }

    for (lookup, save_failure, expected) in [
        (Ok(true), None, RegisterUserError::DuplicateEmail),
        (
            Ok(false),
            Some(RepositoryError::Conflict),
            RegisterUserError::DuplicateEmail,
        ),
        (
            Err(RepositoryError::Unavailable),
            None,
            RegisterUserError::Repository(RepositoryError::Unavailable),
        ),
        (
            Ok(false),
            Some(RepositoryError::Unavailable),
            RegisterUserError::Repository(RepositoryError::Unavailable),
        ),
    ] {
        let repo = Repository {
            lookup,
            save_failure,
        };
        let command =
            RegisterUserCommand::new(EmailAddress::try_from("ada@example.com").unwrap(), "Ada");
        let error = register_user(&repo, command).await.unwrap_err();
        assert_eq!(error, expected);
        if let RegisterUserError::Repository(cause) = error {
            assert_eq!(
                error
                    .source()
                    .and_then(|e| e.downcast_ref::<RepositoryError>()),
                Some(&cause)
            );
        }
    }
}
