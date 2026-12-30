use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    assert_eq!(Money::try_from("184467440737095516.16"),Err(MoneyParseError::AmountOverflow));
}
