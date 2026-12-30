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

pub fn priority_restock_notes(notes: &[String]) -> Vec<String> {
    let mut priority_notes = Vec::new();

    for note in notes {
        let normalized = note.trim().to_lowercase();
        if normalized.is_empty() {
            continue;
        }

        let mentions_urgent = normalized.contains("urgent");
        let mentions_stock = normalized.contains("stock");
        let is_restock_alert = mentions_urgent || mentions_stock;

        if is_restock_alert {
            priority_notes.push(normalized);
        }
    }

    priority_notes
}

pub fn sort_by_name(items: &mut [Item]) {
    items.sort_by(|left, right| left.name.cmp(&right.name));
}

pub fn stock_report(items: &[Item]) -> Vec<&Item> {
    let mut rows: Vec<_> = items.iter().collect();
    rows.sort_by(|a, b| a.quantity.cmp(&b.quantity).then_with(|| a.name.cmp(&b.name)));
    rows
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
