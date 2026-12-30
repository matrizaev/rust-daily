use rust_daily_lesson::*;
#[test]
fn contract() {
    let dto: BulkRegisterDto = serde_json::from_str(r#"{"users":[]}"#).unwrap();
    assert_eq!(
        BulkRegisterCommand::try_from(dto),
        Err(BulkRegisterError::EmptyBatch)
    );
}
