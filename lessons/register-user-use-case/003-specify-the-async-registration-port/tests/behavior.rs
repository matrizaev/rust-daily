use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use application::*;
    fn accepts<R: UserRepository>(repo: &R, user: NewUser) {
        fn send<T>(_: impl std::future::Future<Output = Result<T, RepositoryError>> + Send) {}
        send::<bool>(repo.email_exists("a@b"));
        send::<UserId>(repo.save(user));
    }
    assert_ne!(RepositoryError::Conflict, RepositoryError::Unavailable);
}

#[test]
fn repository_errors_are_typed_values() {
    fn require_traits<T: std::error::Error + Copy + Eq>() {}
    require_traits::<application::RepositoryError>();
}
