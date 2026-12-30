use rust_daily_lesson::{Host, HostValidationError};

#[test]
fn host_representation_is_validated() {
    assert_eq!(
        Host::try_from("localhost").map(|host| host.as_str().to_owned()),
        Ok("localhost".to_owned())
    );
    assert_eq!(Host::try_from(""), Err(HostValidationError::Empty));
    assert_eq!(
        Host::try_from("bad host"),
        Err(HostValidationError::InvalidCharacters)
    );
}

#[test]
fn rejects_whitespace_even_when_it_is_not_an_ascii_space() {
    for value in ["\thost", "host\n", "bad\u{2003}host"] {
        assert_eq!(
            Host::try_from(value),
            Err(HostValidationError::InvalidCharacters)
        );
    }
}
