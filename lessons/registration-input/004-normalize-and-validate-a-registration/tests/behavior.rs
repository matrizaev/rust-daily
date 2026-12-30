use rust_daily_lesson::{
    EmailValidationError, RegisterUserCommand, RegisterUserDto, RegisterUserValidationError,
};
#[test]
fn reports_missing_empty_and_malformed_fields_separately() {
    let command = |email: Option<&str>, name: &str| {
        RegisterUserCommand::try_from(RegisterUserDto {
            email: email.map(str::to_owned),
            display_name: Some(name.into()),
        })
    };
    assert_eq!(
        command(None, "Ada"),
        Err(RegisterUserValidationError::MissingEmail)
    );
    assert_eq!(
        command(Some("a@b"), " \t "),
        Err(RegisterUserValidationError::EmptyDisplayName)
    );
    for (text, error) in [
        ("x@ ", EmailValidationError::MissingDomain),
        ("x", EmailValidationError::MissingAt),
    ] {
        assert_eq!(
            command(Some(text), "Ada"),
            Err(RegisterUserValidationError::InvalidEmail(error))
        );
    }
}
