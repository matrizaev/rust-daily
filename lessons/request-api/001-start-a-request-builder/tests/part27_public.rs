use rust_daily_lesson::RequestBuilder;
#[test]
fn builder_starts_empty_and_tracks_the_latest_method() {
    let empty = RequestBuilder::new();
    assert_eq!(empty, RequestBuilder::default());
    let get = empty.clone().method("GET");
    let post = empty.clone().method(String::from("POST"));
    assert_ne!(empty, get);
    assert_ne!(post, get);
    assert_eq!(get.method("POST"), post);
}
