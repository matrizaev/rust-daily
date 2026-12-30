use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let lines = OrderLines::new(vec![OrderLine{sku:"A".into(),quantity:2}]);
    assert_eq!((&lines).into_iter().count(),1);
    let owned: Vec<OrderLine> = lines.into_iter().collect();
    assert_eq!(owned[0].sku,"A");
}
