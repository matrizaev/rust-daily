use rust_daily_lesson::{Percentage, PercentageError};

#[test]
fn public_examples_still_describe_key_cases() {
    let cases = [
        ("zero", 0, Ok(0)),
        ("maximum", 100, Ok(100)),
        ("too large", 101, Err(PercentageError::OutOfRange)),
    ];

    for (name, input, expected) in cases {
        assert_eq!(
            Percentage::try_from(input).map(Percentage::value),
            expected,
            "case failed: {name}"
        );
    }
}

#[test]
fn the_named_case_macro_is_defined_and_invoked() {
    let source: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(str::split_whitespace)
        .collect();
    assert!(source.contains("macro_rules!percentage_cases"));
    assert!(source.contains("percentage_cases!"));
}
