use rust_daily_lesson::{Item, sort_by_name};

#[test]
fn sorts_items_by_name() {
    let mut items = vec![
        Item {
            sku: "mouse".to_owned(),
            name: "Mouse".to_owned(),
            quantity: 4,
            reserved: 0,
        },
        Item {
            sku: "keyboard".to_owned(),
            name: "Keyboard".to_owned(),
            quantity: 10,
            reserved: 0,
        },
    ];

    sort_by_name(&mut items);

    assert_eq!(items[0].name, "Keyboard");
    assert_eq!(items[1].name, "Mouse");
}

#[test]
fn preserves_the_order_of_matching_names() {
    let row = |sku: &str| Item {
        sku: sku.into(),
        name: "Tape".into(),
        quantity: 2,
        reserved: 0,
    };
    let mut items = [row("Z"), row("A")];
    sort_by_name(&mut items);
    assert_eq!(items.map(|item| item.sku), ["Z", "A"]);
}

#[test]
fn interleaved_shipments_keep_their_order_within_each_name() {
    let names = ["Tape", "Cable", "Mouse"];
    let mut items: Vec<Item> = (0..96)
        .map(|i| Item {
            sku: format!("batch-{i}"),
            name: names[i % names.len()].into(),
            quantity: 1,
            reserved: 0,
        })
        .collect();

    sort_by_name(&mut items);

    for (group, (name, first)) in
        items
            .chunks_exact(32)
            .zip([("Cable", 1), ("Mouse", 2), ("Tape", 0)])
    {
        for (item, index) in group.iter().zip((first..96).step_by(3)) {
            assert_eq!(item.name, name);
            assert_eq!(item.sku, format!("batch-{index}"));
        }
    }
}
