use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    assert_eq!(parse_user("07,A,B").unwrap(), User{id:"07".into(),name:"A".into(),email:"B".into()});
    assert_eq!(parse_user(""), Err(ParseUserError::MissingId));
    assert_eq!(parse_user("7,,B"), Err(ParseUserError::MissingName));
    assert_eq!(parse_user("7,A"), Err(ParseUserError::MissingEmail));
}

#[test]
fn rejects_empty_columns() {
    assert_eq!(parse_user(",Ada,a@b"), Err(ParseUserError::MissingId));
    assert_eq!(parse_user("7,,a@b"), Err(ParseUserError::MissingName));
    assert_eq!(parse_user("7,Ada,"), Err(ParseUserError::MissingEmail));
}
