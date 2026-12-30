use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let notes = [" STOCK ".into(), "stock".into()];
    assert_eq!(priority_restock_notes(&notes), ["stock", "stock"]);
}
