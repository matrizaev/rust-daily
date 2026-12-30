use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let c = Config {
        service_url: String::new(),
        max_connections: 0,
        ..Config::default()
    };
    assert_eq!(c.validate(), Err(ConfigError::EmptyServiceUrl));
}

#[test]
fn nonempty_url_does_not_require_trimming() {
    assert_eq!(Config::default().with_service_url(" ").validate(), Ok(()));
}
