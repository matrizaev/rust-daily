use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    use domain::*;
    let make = |item_id, quantity| ReservationCommand::try_from(ReservationRequest{item_id,quantity});
    assert_eq!(make(0,0),Err(ReservationRequestError::InvalidItemId));
    assert_eq!(make(1,0),Err(ReservationRequestError::ZeroQuantity));
    let command=make(1,2).unwrap();
    assert_eq!((command.item_id().value(),command.quantity().value()),(1,2));
}
