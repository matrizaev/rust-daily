use rust_daily_lesson::{OrderLine, OrderLines, OrderLinesError};
#[test]
fn validates_nonempty_lines() {
    assert_eq!(
        OrderLines::try_from(Vec::new()),
        Err(OrderLinesError::Empty)
    );
}
#[test]
fn drains_every_line_in_order_and_keeps_the_wrapper_usable() {
    let rows = ["B", "A"].map(|sku| OrderLine {
        sku: sku.into(),
        quantity: 1,
    });
    let mut lines = OrderLines::try_from(rows.to_vec()).unwrap();
    assert_eq!(lines.iter().len(), 2);
    for line in &mut lines {
        line.quantity += 1;
    }
    let drain: std::vec::Drain<'_, OrderLine> = lines.drain();
    let drained: Vec<_> = drain.map(|line| (line.sku, line.quantity)).collect();
    assert_eq!(drained, [("B".to_owned(), 2), ("A".to_owned(), 2)]);
    assert!(lines.is_empty());
    assert_eq!((&lines).into_iter().count(), 0);
    assert_eq!(lines.into_iter().count(), 0);
}
