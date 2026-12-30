use rust_daily_lesson::*;
#[test]
fn contract() {
    for (s, p) in [("INFO", 0), ("WARN", 1), ("ERROR", 2)] {
        assert_eq!(LogLevel::parse(s).map(alert_priority), Some(p));
    }
    for input in ["debug", "info", " Warn ", "ERROR "] {
        assert_eq!(LogLevel::parse(input), None);
    }
}
