use rust_daily_lesson::{total_quantity, unavailable_count, Item};
#[test]
fn counts_unavailable_lines_without_subtracting_reservations() {
    let stock = |quantity, reserved| Item {
        sku: "B1".into(),
        name: "Batteries".into(),
        quantity,
        reserved,
    };
    let inventory = [stock(3, 3), stock(2, 4), stock(5, 1)];
    assert_eq!(unavailable_count(&[]), 0);
    assert_eq!(unavailable_count(&inventory), 2usize);
    assert_eq!(total_quantity(&inventory), 10);

    let large = [stock(u32::MAX, 0), stock(1, 0)];
    assert_eq!(total_quantity(&large), u64::from(u32::MAX) + 1);
}
