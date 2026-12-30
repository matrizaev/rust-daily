include!("../src/lib.rs");
#[test]
fn movements_require_exact_results_within_the_unsigned_range() {
    let cents = Money::from_cents;
    assert_eq!(cents(0).checked_sub(cents(1)), None);
    assert_eq!(cents(u64::MAX).checked_add(cents(1)), None);
    assert_eq!(cents(75).checked_sub(cents(20)), Some(cents(55)));
    assert_eq!(cents(75).checked_add(cents(20)), Some(cents(95)));
    assert_eq!(cents(20).checked_sub(cents(20)), Some(cents(0)));
    assert_eq!(
        cents(u64::MAX - 1).checked_add(cents(1)),
        Some(cents(u64::MAX))
    );
}
