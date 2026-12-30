use rust_daily_lesson::{Host, HostValidationError};

#[test]
fn host_try_from_string_reuses_validation() {
    assert_eq!(
        Host::try_from("localhost".to_owned()).map(|host| host.as_str().to_owned()),
        Ok("localhost".to_owned())
    );
    assert_eq!(
        Host::try_from(String::new()),
        Err(HostValidationError::Empty)
    );
    assert_eq!(
        Host::try_from("bad host".to_owned()),
        Err(HostValidationError::InvalidCharacters)
    );
}

#[test]
fn consumes_the_original_host_buffer() {
    let input = String::from("api.example.com");
    let pointer = input.as_ptr();
    let host = Host::try_from(input).unwrap();
    assert_eq!(host.as_str(), "api.example.com");
    assert_eq!(host.as_str().as_ptr(), pointer);
}
