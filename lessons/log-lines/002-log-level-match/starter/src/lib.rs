#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEntry<'a> {
    pub level: &'a str,
    pub message: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogView<'a> {
    pub entries: &'a [LogEntry<'a>],
}

impl<'a> LogView<'a> {
    pub fn first_message(&self, level: &str) -> Option<&'a str> {
        self.entries.iter().find(|entry| entry.level == level).map(|entry| entry.message)
    }
}
