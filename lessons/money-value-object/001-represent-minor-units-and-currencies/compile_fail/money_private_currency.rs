use rust_daily_lesson::{Currency, Money};

fn main() {
    let value = Money::new(500, Currency::Usd);
    let _ = value.currency;
}
