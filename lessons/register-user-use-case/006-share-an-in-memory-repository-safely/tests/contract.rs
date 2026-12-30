use rust_daily_lesson::{application::*, infrastructure::*, *};
#[actix_rt::test]
async fn handles_share_ids() {
    let r = InMemoryUserRepository::new();
    let copy = r.clone();
    let record = |email: &str| {
        NewUser::from_command(RegisterUserCommand::new(email.parse().unwrap(), "Ada"))
    };
    assert_eq!(r.save(record("a@b")).await.unwrap().value(), 1);
    assert_eq!(copy.email_exists("a@b").await, Ok(true));
    assert_eq!(
        copy.save(record("a@b")).await,
        Err(RepositoryError::Conflict)
    );
    assert_eq!(r.save(record("b@c")).await.unwrap().value(), 2);
}
