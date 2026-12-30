use rust_daily_lesson::ConfigLoadError;

#[test]
fn exposes_stable_error_kinds() {
    let kind: fn(&ConfigLoadError) -> &'static str = ConfigLoadError::kind;
    assert_eq!(
        kind(&ConfigLoadError::MissingEnvironment),
        "missing_environment"
    );
    assert_eq!(ConfigLoadError::InvalidPort.kind(), "invalid_port");
    assert_eq!(ConfigLoadError::FileRead.kind(), "file_read");
}
