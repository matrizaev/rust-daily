use rust_daily_lesson::*;
#[test]
fn contract() {
    for v in [0u16, 50, 100] {
        assert_eq!(Percentage::try_from(v).map(Percentage::value), Ok(v as u8));
    }
    for v in [101, 256, u16::MAX] {
        assert_eq!(Percentage::try_from(v), Err(PercentageError::OutOfRange));
    }
}
