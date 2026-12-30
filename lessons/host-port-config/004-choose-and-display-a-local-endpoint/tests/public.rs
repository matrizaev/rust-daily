use rust_daily_lesson::{Endpoint, Host, Port};
#[test]
fn endpoint_default() {
    assert_eq!(Host::localhost().as_str(), "localhost");
    assert_eq!(Port::LOCAL_DEVELOPMENT.value(), 8080);
    assert_eq!(
        Endpoint::default(),
        Endpoint::new(Host::localhost(), Port::LOCAL_DEVELOPMENT)
    );
}
