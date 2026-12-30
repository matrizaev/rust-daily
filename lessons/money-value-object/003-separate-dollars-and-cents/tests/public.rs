use rust_daily_lesson::*;

#[test]
fn checks_behavior() {
    assert_eq!(decimal_parts("7"), Ok((7, 0)));
    assert_eq!(decimal_parts("4.3"), Ok((4, 30)));
    assert_eq!(decimal_parts("1.02"), Ok((1, 2)));
    assert_eq!(decimal_parts("-2"), Err(MoneyParseError::InvalidDigits));
    assert_eq!(decimal_parts("1."), Err(MoneyParseError::InvalidDigits));
    assert_eq!(
        decimal_parts("1.125"),
        Err(MoneyParseError::TooManyDecimalPlaces)
    );
    assert_eq!(decimal_parts(""), Err(MoneyParseError::Empty));
}

#[test]
fn precision_and_numeric_range_are_distinct_errors() {
    assert_eq!(
        decimal_parts("1.2xx"),
        Err(MoneyParseError::TooManyDecimalPlaces)
    );
    assert_eq!(
        decimal_parts("18446744073709551616"),
        Err(MoneyParseError::AmountOverflow)
    );
    assert_eq!(decimal_parts(""), Err(MoneyParseError::Empty));
}

#[test]
fn requires_unsigned_ascii_digit_columns() {
    for text in ["+2", ".2", " 2", "1.+2", "1.a"] {
        assert_eq!(
            decimal_parts(text),
            Err(MoneyParseError::InvalidDigits),
            "{text}"
        );
    }
}

#[test]
fn keeps_the_whole_part_independent_of_cents() {
    let parts: (u64, u64) = decimal_parts("18446744073709551615.99").unwrap();
    assert_eq!(parts, (u64::MAX, 99));
}
