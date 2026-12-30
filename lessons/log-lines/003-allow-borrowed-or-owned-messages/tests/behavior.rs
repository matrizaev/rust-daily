use rust_daily_lesson::LogMessage;
use std::borrow::Cow;
#[test]
fn leaves_unchanged_text_borrowed_and_replaces_each_tab() {
    let plain = String::from("  two words  ");
    let normalized = LogMessage::normalized(&plain);
    assert!(matches!(normalized.text, Cow::Borrowed(s) if std::ptr::eq(s, plain.as_str())));
    assert!(matches!(LogMessage::normalized("a\t\tb\t").text, Cow::Owned(s) if s=="a  b "));
}
