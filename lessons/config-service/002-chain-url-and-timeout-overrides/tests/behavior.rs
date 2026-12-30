use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let c = Config::default().with_timeout(5).with_service_url("https://example.org");
    assert_eq!(c.timeout_seconds, Some(5));
    assert_eq!(c.service_url, "https://example.org");
    assert_eq!(c.max_connections, 32);
}

#[test]
fn overrides_preserve_custom_settings_in_both_orders() {
    let base = Config {
        max_connections: 8,
        use_tls: true,
        ..Config::default()
    };
    let url = String::from("https://service.example");
    let first = base.clone().with_service_url(url.clone()).with_timeout(17);
    let second = base.with_timeout(17).with_service_url(url.as_str());
    for config in [first, second] {
        assert_eq!(config.service_url, url);
        assert_eq!(config.timeout_seconds, Some(17));
        assert_eq!(config.max_connections, 8);
        assert!(config.use_tls);
    }
}
