use rust_daily_lesson::{RegisterUserValidationError, RegistrationFailure};

fn main() {
    let error = RegistrationFailure::from(RegisterUserValidationError::EmptyEmail);
    match error {
        RegistrationFailure::Invalid(_) => (),
    }
}
