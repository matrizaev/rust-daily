use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let item = |name: &str, quantity| Item { name:name.into(),sku:String::new(),quantity,reserved:0 };
    let rows = [item("B",1),item("A",1),item("Z",0)];
    assert_eq!(stock_report(&rows), [&rows[2],&rows[1],&rows[0]]);
    assert_eq!(rows[0].name, "B");
}
