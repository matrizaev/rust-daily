use rust_daily_lesson::{available_names, Item};

#[test]
fn collects_only_available_item_names() {
    let items = vec![
        Item {
            name: "Keyboard".to_owned(),
            sku: "1".to_owned(),
            quantity: 10,
            reserved: 2,
        },
        Item {
            name: "Mouse".to_owned(),
            sku: "2".to_owned(),
            quantity: 4,
            reserved: 4,
        },
    ];

    assert_eq!(available_names(&items), vec!["Keyboard"]);
}

#[test]
fn excludes_overallocated_items_and_borrows_each_available_name() {
    let stock = |name: &str, quantity| Item {
        sku: name.into(),
        name: name.into(),
        quantity,
        reserved: 1,
    };
    let items = [stock("Tape", 2), stock("Paper", 0), stock("Ink", 3)];
    let names = available_names(&items);
    assert_eq!(names, ["Tape", "Ink"]);
    assert!(std::ptr::eq(names[1], items[2].name.as_str()));
}
