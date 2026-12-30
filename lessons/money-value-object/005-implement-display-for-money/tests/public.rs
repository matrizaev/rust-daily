use rust_daily_lesson::{Currency, Money};

#[test]
fn formats_correctly() {
    assert_eq!(Money::new(1999, Currency::Usd).to_string(), "$19.99");
    assert_eq!(Money::new(500, Currency::Eur).to_string(), "€5.00");
    assert_eq!(Money::new(725, Currency::Gbp).to_string(), "£7.25");
    assert_eq!(Money::new(5, Currency::Usd).to_string(), "$0.05");
}

#[test]
fn preserves_every_minor_unit_on_large_amounts() {
    assert_eq!(
        Money::new(u64::MAX, Currency::Eur).to_string(),
        "€184467440737095516.15"
    );
}
