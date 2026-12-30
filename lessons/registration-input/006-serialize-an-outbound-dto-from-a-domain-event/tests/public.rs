use rust_daily_lesson::{UserRegistered, UserRegisteredDto};

#[test]
fn serializes_outbound_dto_shape() {
    let dto = UserRegisteredDto::from(UserRegistered {
        user_id: 42,
        email: "ada@example.com".to_owned(),
    });

    let json = serde_json::to_value(&dto).expect("DTO should serialize");

    assert_eq!(
        json,
        serde_json::json!({
            "id": "42",
            "email": "ada@example.com"
        })
    );
}

#[test]
fn moves_the_event_email_and_keeps_all_id_digits() {
    let email = String::from("sam@example.com");
    let pointer = email.as_ptr();
    let dto = UserRegisteredDto::from(UserRegistered {
        user_id: u64::MAX,
        email,
    });
    assert_eq!(dto.id, u64::MAX.to_string());
    assert_eq!(dto.email, "sam@example.com");
    assert_eq!(dto.email.as_ptr(), pointer);
}
