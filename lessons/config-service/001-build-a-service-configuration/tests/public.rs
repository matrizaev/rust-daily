use rust_daily_lesson::Config;

#[test]
fn config_groups_owned_service_settings() {
    let config = Config {
        service_url: "http://localhost:8080".to_owned(),
        max_connections: 32usize,
        use_tls: false,
    };

    assert_eq!(config.service_url, "http://localhost:8080");
    assert_eq!(config.max_connections, 32);
    assert!(!config.use_tls);
}

#[test]
fn config_supports_comparison_cloning_and_debugging() {
    fn check_traits<T: std::fmt::Debug + Clone + Eq>() {}
    check_traits::<Config>();
    let config = Config::default();
    assert_eq!(config.clone(), config);
}
