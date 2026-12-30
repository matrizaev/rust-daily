use rust_daily_lesson::{load_port, load_port_with_context, ConfigLoadError};

#[test]
fn loads_and_parses_port() {
    let port =
        load_port(|key| (key == "APP_PORT").then(|| "8080".to_owned())).expect("port should load");

    assert_eq!(port, 8080);
}

#[test]
fn missing_value_remains_typed() {
    assert!(matches!(
        load_port(|_| None),
        Err(ConfigLoadError::MissingEnvironment)
    ));
}

#[test]
fn application_boundary_adds_context() {
    let error = load_port_with_context(|_| None).expect_err("port is missing");

    assert!(format!("{error:#}").contains("failed to load APP_PORT"));
    assert!(format!("{error:#}").contains("missing APP_PORT"));
}

#[test]
fn loads_a_real_endpoint_and_preserves_parse_context() {
    use rust_daily_lesson::{load_endpoint, Host};
    let path = std::env::temp_dir().join(format!("service-{}.port", std::process::id()));
    std::fs::write(&path, " 8443\n").unwrap();
    let host = Host::try_from("api.example.com").unwrap();
    let endpoint = load_endpoint(host.clone(), &path).unwrap();
    assert_eq!(endpoint.to_string(), "api.example.com:8443");
    std::fs::write(&path, " 0\n").unwrap();
    let zero = load_endpoint(host, &path).unwrap_err();
    assert!(format!("{zero:#}").contains(&path.display().to_string()));
    assert!(matches!(
        zero.downcast_ref::<ConfigLoadError>(),
        Some(ConfigLoadError::ZeroPort)
    ));
    std::fs::write(&path, "wrong").unwrap();
    let err = load_endpoint(Host::localhost(), &path).unwrap_err();
    std::fs::remove_file(&path).unwrap();
    assert!(err.to_string().contains(&path.display().to_string()));
    assert!(matches!(
        err.downcast_ref::<ConfigLoadError>(),
        Some(ConfigLoadError::InvalidPort(_))
    ));
}

#[test]
fn wraps_the_original_loader_error_and_forwards_valid_ports() {
    let loaded: anyhow::Result<u16> =
        load_port_with_context(|key| (key == "APP_PORT").then(|| "443".to_owned()));
    assert_eq!(loaded.unwrap(), 443);
    let missing = load_port_with_context(|_| None).unwrap_err();
    assert!(matches!(
        missing.downcast_ref::<ConfigLoadError>(),
        Some(ConfigLoadError::MissingEnvironment)
    ));
    let malformed = load_port_with_context(|_| Some("broken".into())).unwrap_err();
    assert!(malformed.to_string().contains("failed to load APP_PORT"));
    assert!(matches!(
        malformed.downcast_ref::<ConfigLoadError>(),
        Some(ConfigLoadError::InvalidPort(_))
    ));
}

#[test]
fn configuration_loaders_reject_zero_ports() {
    assert!(matches!(
        load_port(|_| Some("0".into())),
        Err(ConfigLoadError::ZeroPort)
    ));
    let error = load_port_with_context(|_| Some("0".into())).unwrap_err();
    assert!(format!("{error:#}").contains("failed to load APP_PORT"));
    assert!(matches!(
        error.downcast_ref::<ConfigLoadError>(),
        Some(ConfigLoadError::ZeroPort)
    ));
}
