use rust_daily_lesson::{RegisterUserValidationError, RegistrationFailure};
#[test]
fn preserves_the_cause_behind_one_public_message() {
    for cause in [
        RegisterUserValidationError::EmptyEmail,
        RegisterUserValidationError::MissingDisplayName,
    ] {
        let err = RegistrationFailure::from(cause);
        assert_eq!(err, RegistrationFailure::Invalid(cause));
        assert_eq!(err.to_string(), "invalid registration");
        assert_eq!(
            std::error::Error::source(&err).unwrap().downcast_ref(),
            Some(&cause)
        );
    }
}
