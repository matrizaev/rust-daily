use rust_daily_lesson::{Request, RequestBuilder};

#[test]
fn documented_builder_flow_works() {
    assert_eq!(
        RequestBuilder::default()
            .method("GET")
            .path("/items")
            .build(),
        Ok(Request {
            method: "GET".to_owned(),
            path: "/items".to_owned(),
            body: None,
        })
    );
}

#[test]
fn the_rustdoc_example_checks_both_build_results() {
    let docs: String = include_str!("../src/lib.rs")
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("///"))
        .flat_map(str::split_whitespace)
        .collect();
    assert!(docs.matches("```").count() >= 2, "Add a fenced Rust example.");
    assert!(docs.contains("Ok(") && docs.contains("Err(") && docs.contains("MissingMethod"));
    assert!(docs.contains(".method(") && docs.contains(".path("));
    assert!(!docs.contains(".unwrap(") && !docs.contains(".expect("));
}
