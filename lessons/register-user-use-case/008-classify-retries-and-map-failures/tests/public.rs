use rust_daily_lesson::{
    application::{RegisterUserError, RepositoryError},
    RegisterUserValidationError, RegistrationFailure,
};
use std::error::Error;
#[test]
fn classifies_typed_service_failures_without_exposing_the_cause() {
    for (cause, status, retry) in [
        (RegisterUserError::DuplicateEmail, 409, false),
        (RegisterUserError::TimedOut, 504, false),
        (
            RegisterUserError::Repository(RepositoryError::Unavailable),
            503,
            true,
        ),
        (
            RegisterUserError::Repository(RepositoryError::Conflict),
            409,
            false,
        ),
    ] {
        let error = RegistrationFailure::from(cause);
        assert_eq!((error.status_code(), error.is_retryable()), (status, retry));
        assert_eq!(error.to_string(), "registration failed");
        assert_eq!(
            error.source().unwrap().downcast_ref::<RegisterUserError>(),
            Some(&cause)
        );
    }
    let invalid = RegistrationFailure::from(RegisterUserValidationError::MissingEmail);
    assert_eq!(
        (invalid.status_code(), invalid.is_retryable()),
        (400, false)
    );
}
