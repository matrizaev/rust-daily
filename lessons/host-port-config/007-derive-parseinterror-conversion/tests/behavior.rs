use rust_daily_lesson::{parse_port, ConfigLoadError};
use std::error::Error;
use std::num::ParseIntError;
#[test]
fn zero_has_its_own_kind_and_message() {
    let error = parse_port("0").unwrap_err();
    assert!(matches!(error, ConfigLoadError::ZeroPort));
    assert_eq!(error.kind(), "zero_port");
    assert_eq!(error.to_string(), "port must be positive");
}
#[test]
fn preserves_the_cause_for_values_outside_the_port_range() {
    let cause = "65536".parse::<u16>().unwrap_err();
    let converted: ConfigLoadError = cause.clone().into();
    for error in [converted, parse_port("65536").unwrap_err()] {
        assert_eq!(
            error.source().unwrap().downcast_ref::<ParseIntError>(),
            Some(&cause)
        );
    }
}
