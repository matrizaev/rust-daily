use rust_daily_lesson::{OrderLine, OrderLines};
#[test]
fn consumes_skus_in_order_without_reallocating_them() {
    let rows = OrderLines::new(
        ["X", "Y", "X"]
            .into_iter()
            .map(|sku| OrderLine {
                sku: sku.to_owned(),
                quantity: 1,
            })
            .collect(),
    );
    let pointers: Vec<_> = rows.as_slice().iter().map(|row| row.sku.as_ptr()).collect();
    let skus: Vec<String> = rust_daily_lesson::into_skus(rows);
    assert_eq!(skus, ["X", "Y", "X"]);
    assert_eq!(
        skus.iter().map(|sku| sku.as_ptr()).collect::<Vec<_>>(),
        pointers
    );
}
