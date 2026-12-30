#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    pub sku: String,
    pub name: String,
    pub quantity: u32,
    pub reserved: u32,
}

pub fn available_names(items: &[Item]) -> Vec<&str> {
    items
        .iter()
        .filter_map(|item| {
            if item.quantity > item.reserved {
                Some(item.name.as_str())
            } else {
                None
            }
        })
        .collect()
}

pub fn total_quantity(items: &[Item]) -> u64 {
    items.iter().fold(0, |total, item| total + u64::from(item.quantity))
}

pub fn unavailable_count(items: &[Item]) -> usize {
    items.iter().filter(|item| item.quantity <= item.reserved).count()
}

#[cfg(test)]
#[test]
fn reserved_stock_is_still_on_hand() {
    let stock = [Item {
        sku: "B1".into(),
        name: "Batteries".into(),
        quantity: 5,
        reserved: 5,
    }];
    assert_eq!((total_quantity(&[]), unavailable_count(&[])), (0, 0));
    assert_eq!((total_quantity(&stock), unavailable_count(&stock)), (5, 1));
}
