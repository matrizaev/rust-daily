use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    assert_eq!(AccountId::new(42).value(),42);
    assert_eq!(Money::from_cents(u64::MAX).cents(),u64::MAX);
}
