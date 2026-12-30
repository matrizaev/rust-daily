use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let err=load_endpoint(Host::localhost(),std::path::Path::new("absent/service.port")).unwrap_err();
    assert!(err.to_string().contains("absent/service.port"));
    assert!(err.downcast_ref::<ConfigLoadError>().is_some());
}
