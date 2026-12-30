use rust_daily_lesson::{BuildError, RawRequest, Request};

#[test]
fn converts_complete_raw_request() {
    assert_eq!(
        Request::try_from(RawRequest {
            method: Some("GET".to_owned()),
            path: Some("/health".to_owned()),
            body: Some("{}".to_owned()),
        }),
        Ok(Request {
            method: "GET".to_owned(),
            path: "/health".to_owned(),
            body: Some("{}".to_owned()),
        })
    );
}

#[test]
fn reports_missing_request_fields() {
    assert_eq!(
        Request::try_from(RawRequest {
            method: None,
            path: Some("/health".to_owned()),
            body: None,
        }),
        Err(BuildError::MissingMethod)
    );
    assert_eq!(
        Request::try_from(RawRequest {
            method: Some("GET".to_owned()),
            path: None,
            body: None,
        }),
        Err(BuildError::MissingPath)
    );
}

#[test]
fn keeps_an_absent_body_and_uses_builder_error_order() {
    let raw = RawRequest {
        method: None,
        path: None,
        body: Some("ignored".into()),
    };
    assert_eq!(Request::try_from(raw), Err(BuildError::MissingMethod));
    let raw = RawRequest {
        method: Some("POST".into()),
        path: Some("/items".into()),
        body: None,
    };
    assert_eq!(Request::try_from(raw).unwrap().body, None);
}
