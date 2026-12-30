use rust_daily_lesson::infrastructure::InMemoryUserRepository;
#[actix_rt::test]
async fn starts_empty() {
    let repo = InMemoryUserRepository::new();
    let copy = repo.clone();
    assert_eq!(copy.len().await, 0);
    assert_eq!(InMemoryUserRepository::default().len().await, 0);
}

#[test]
fn handles_are_debuggable_and_shared_across_threads() {
    fn traits<T: Clone + std::fmt::Debug + Send + Sync>() {}
    traits::<InMemoryUserRepository>();
}
