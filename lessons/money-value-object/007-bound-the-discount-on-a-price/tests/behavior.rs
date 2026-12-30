use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    let price = Money::new(u64::MAX, Currency::Gbp);
    assert_eq!(price.discount(Percentage::try_from(100).unwrap()), price);
    assert_eq!(
        Money::new(51, Currency::Usd)
            .discount(Percentage::try_from(50).unwrap())
            .amount(),
        25
    );
}

#[test]
fn rounds_down_after_applying_a_partial_discount() {
    let price = Money::new(u64::MAX, Currency::Eur);
    for rate in [0u16, 1, 37, 99] {
        let expected = (u128::from(u64::MAX) * u128::from(rate) / 100) as u64;
        assert_eq!(
            price.discount(Percentage::try_from(rate).unwrap()),
            Money::new(expected, Currency::Eur)
        );
    }
}
