use rust_daily_lesson::{parse_user, ParseUserError};
use std::error::Error;
use std::num::ParseIntError;
#[test]
fn preserves_the_numeric_cause_and_display_message() {
    for value in ["bad", "18446744073709551616"] {
        let cause = value.parse::<u64>().unwrap_err();
        let error = parse_user(&format!("{value},Ada,a@b")).unwrap_err();
        assert_eq!(error, ParseUserError::from(cause.clone()));
        assert_eq!(error.to_string(), "invalid id");
        assert_eq!(
            error.source().unwrap().downcast_ref::<ParseIntError>(),
            Some(&cause)
        );
    }
}
#[test]
fn missing_columns_have_no_numeric_cause() {
    for row in ["", "1,,a@b", "1,Ada"] {
        assert!(parse_user(row).unwrap_err().source().is_none());
    }
}
