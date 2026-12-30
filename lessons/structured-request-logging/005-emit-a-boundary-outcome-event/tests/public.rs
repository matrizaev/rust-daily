use rust_daily_lesson::register_attempt_event;

#[test]
fn emits_success_and_failure_outcomes() {
    register_attempt_event("req-1", Some("user-7"), true);
    register_attempt_event("req-2", None, false);
}

#[actix_rt::test]
async fn registered_and_rejected() {
    use rust_daily_lesson::*;
    let repo = infrastructure::InMemoryUserRepository::new();
    let input = || RegisterUserDto { email:Some("a@b".into()), display_name:Some("A".into()) };
    assert_eq!(trace_registration("1",&repo,input()).await.status,201);
    assert_eq!(trace_registration("2",&repo,input()).await.status,409);
}
