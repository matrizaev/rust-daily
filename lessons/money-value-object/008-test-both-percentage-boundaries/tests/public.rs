use rust_daily_lesson::Percentage;

#[test]
fn public_valid_cases_match() {
    for (input, expected) in [(0, 0), (25, 25), (100, 100)] {
        assert_eq!(Percentage::try_from(input).map(Percentage::value), Ok(expected));
    }
}

#[test]
fn both_tables_run_as_tests_alongside_the_discount_case() {
    let source: String = include_str!("../src/lib.rs")
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(str::split_whitespace)
        .collect();
    assert!(
        source.matches("#[test]").count() >= 3,
        "Keep the discount test and add separate valid and invalid table tests."
    );
}
