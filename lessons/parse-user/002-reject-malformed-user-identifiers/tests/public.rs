use rust_daily_lesson::{parse_user, ParseUserError, User};

#[test]
fn parses_valid_user() {
    assert_eq!(
        parse_user("42,Ada,ada@example.com"),
        Ok(User {
            id: 42,
            name: "Ada".to_owned(),
            email: "ada@example.com".to_owned(),
        })
    );
}

#[test]
fn returns_named_parse_errors() {
    assert_eq!(parse_user(""), Err(ParseUserError::MissingId));
    assert_eq!(
        parse_user("42,,ada@example.com"),
        Err(ParseUserError::MissingName)
    );
    assert_eq!(parse_user("42,Ada"), Err(ParseUserError::MissingEmail));
    assert_eq!(
        parse_user("nope,Ada,ada@example.com"),
        Err(ParseUserError::InvalidId)
    );
}

#[test]
fn rejects_empty_columns() {
    assert_eq!(parse_user(",Ada,a@b"), Err(ParseUserError::MissingId));
    assert_eq!(parse_user("7,,a@b"), Err(ParseUserError::MissingName));
    assert_eq!(parse_user("7,Ada,"), Err(ParseUserError::MissingEmail));
}

#[test]
fn only_accepts_numbers_in_the_u64_range() {
    let user = parse_user("18446744073709551615,Ada,a@b").unwrap();
    assert_eq!(user.id, u64::MAX);
    for row in ["18446744073709551616,Ada,a@b", "-1,Ada,a@b"] {
        assert_eq!(parse_user(row), Err(ParseUserError::InvalidId));
    }
}
