use rust_daily_lesson::{Secret, log_authentication_attempt};

#[test]
fn secret_display_is_always_redacted() {
    let secret = Secret::new("correct horse battery staple");

    assert_eq!(secret.to_string(), "[redacted]");
    assert_eq!(format!("{secret:?}"), "[redacted]");
    assert!(!secret.is_empty());
    assert!(Secret::new("").is_empty());
    log_authentication_attempt("req-1", secret);
}
