use rust_daily_lesson::*;
#[test]
fn contract() {
    let entry = |level| LogEntry {
        level,
        message: "disk\tfull",
    };
    assert!(AlertEntry::from_log(entry("TRACE")).is_none());
    let alert = AlertEntry::from_log(entry("WARN")).unwrap();
    let error = AlertEntry::from_log(entry("ERROR")).unwrap();
    let info = AlertEntry::from_log(entry("INFO")).unwrap();
    assert_eq!(info.level, LogLevel::Info);
    assert_eq!(alert.level, LogLevel::Warn);
    assert_eq!(error.level, LogLevel::Error);
    assert_eq!(alert_messages(&[alert, error]), ["disk full", "disk full"]);
}
