use rust_daily_lesson::{BuildError, Request, RequestBuilder};

#[test]
fn builds_complete_request() {
    assert_eq!(
        RequestBuilder::new().method("GET").path("/health").build(),
        Ok(Request {
            method: "GET".to_owned(),
            path: "/health".to_owned(),
            body: None,
        })
    );
}

#[test]
fn reports_missing_fields() {
    assert_eq!(
        RequestBuilder::new().path("/health").build(),
        Err(BuildError::MissingMethod)
    );
    assert_eq!(
        RequestBuilder::new().method("GET").build(),
        Err(BuildError::MissingPath)
    );
}

#[test]
fn missing_method_takes_priority_and_path_accepts_owned_strings() {
    assert_eq!(
        RequestBuilder::new().build(),
        Err(BuildError::MissingMethod)
    );
    let request = RequestBuilder::new()
        .path(String::from("/items"))
        .method("POST")
        .build()
        .unwrap();
    assert_eq!(request.path, "/items");
    assert_eq!(request.method, "POST");
}
