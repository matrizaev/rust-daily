use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use domain::*;
    assert!(ItemId::new(-1).is_none());
    assert!(ItemId::new(0).is_none());
    assert!(Quantity::new(0).is_none());
    assert_eq!(ItemId::new(5).unwrap().value(),5);
    assert_eq!(Quantity::new(3).unwrap().value(),3);
}
