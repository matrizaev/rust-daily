use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use application::*;
    use domain::*;
    assert!(ReservationId::new(-1).is_none());
    let receipt=ReservationReceipt::new(ReservationId::new(3).unwrap(),ItemId::new(2).unwrap(),Quantity::new(1).unwrap());
    assert_eq!((receipt.reservation_id().value(),receipt.item_id().value(),receipt.quantity().value()),(3,2,1));
}
