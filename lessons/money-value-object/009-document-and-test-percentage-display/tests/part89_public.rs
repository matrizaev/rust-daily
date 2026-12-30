use rust_daily_lesson::Percentage;

#[test]
fn documented_usage_remains_valid() -> Result<(), rust_daily_lesson::PercentageError> {
    let percentage = Percentage::try_from(75)?;
    assert_eq!(percentage.value(), 75);
    Ok(())
}

#[test]
fn the_example_propagates_conversion_errors() {
    let docs: String = include_str!("../src/lib.rs")
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("///"))
        .flat_map(str::split_whitespace)
        .collect();
    let example = docs
        .split("```")
        .skip(1)
        .step_by(2)
        .find(|block| block.contains("try_from(") && block.contains("assert_eq!("))
        .expect("Show a TryFrom call and its assertion in the same fenced example.");
    assert!(
        example.contains('?'),
        "Use ? to propagate a conversion error."
    );
    assert!(
        !example.contains(".unwrap(") && !example.contains(".expect("),
        "Return the conversion error to the caller instead of panicking."
    );
}
