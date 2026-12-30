use rust_daily_lesson::*;
#[test]
fn contract() {
    let rows = [
        LogEntry {
            level: "INFO",
            message: "ready",
        },
        LogEntry {
            level: "INFO",
            message: "again",
        },
    ];
    let view = LogView { entries: &rows };
    assert_eq!(view.first_message("INFO"), Some("ready"));
    assert_eq!(view.first_message("ERROR"), None);
}

#[test]
fn borrowed_entries_and_views_are_copyable_debug_values() {
    fn check_traits<T: std::fmt::Debug + Copy + Eq>() {}
    check_traits::<rust_daily_lesson::LogEntry<'_>>();
    check_traits::<rust_daily_lesson::LogView<'_>>();
}

#[test]
fn finds_a_later_exact_match_that_outlives_the_view() {
    let message = String::from("disk full");
    let entries = [
        LogEntry {
            level: "INFO",
            message: "ready",
        },
        LogEntry {
            level: "WARN",
            message: &message,
        },
    ];
    let selected = {
        let view = LogView { entries: &entries };
        assert_eq!(view.first_message("warn"), None);
        view.first_message("WARN")
    };
    assert_eq!(selected, Some(message.as_str()));
}
