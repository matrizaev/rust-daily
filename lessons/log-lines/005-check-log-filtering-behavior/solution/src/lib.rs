use std::borrow::Cow;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogEntry<'a> {
    pub level: &'a str,
    pub message: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogView<'a> {
    pub entries: &'a [LogEntry<'a>],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Warn,
    Error,
}

pub fn alert_priority(level: LogLevel) -> u8 {
    match level {
        LogLevel::Info => 0,
        LogLevel::Warn => 1,
        LogLevel::Error => 2,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogMessage<'a> {
    pub text: Cow<'a, str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlertEntry<'a> {
    pub level: LogLevel,
    pub message: LogMessage<'a>,
}

pub fn alert_messages<'a>(entries: &'a [AlertEntry<'a>]) -> Vec<&'a str> {
    entries
        .iter()
        .filter_map(|entry| match entry.level {
            LogLevel::Warn | LogLevel::Error => Some(entry.message.text.as_ref()),
            LogLevel::Info => None,
        })
        .collect()
}

impl<'a> LogMessage<'a> {
    pub fn normalized(text: &'a str) -> Self {
        let text = if text.contains('\t') {
            Cow::Owned(text.replace('\t', " "))
        } else {
            Cow::Borrowed(text)
        };
        Self { text }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(level: LogLevel, message: &'static str) -> AlertEntry<'static> {
        AlertEntry {
            level,
            message: LogMessage {
                text: message.into(),
            },
        }
    }

    #[test]
    fn keeps_warning_and_error_messages() {
        let entries = [
            entry(LogLevel::Warn, "slow response"),
            entry(LogLevel::Error, "write failed"),
        ];

        assert_eq!(
            alert_messages(&entries),
            vec!["slow response", "write failed"]
        );
    }

    #[test]
    fn skips_info_messages() {
        let entries = [
            entry(LogLevel::Info, "started"),
            entry(LogLevel::Warn, "slow response"),
        ];

        assert_eq!(alert_messages(&entries), vec!["slow response"]);
    }
}

impl<'a> LogView<'a> {
    pub fn first_message(&self, level: &str) -> Option<&'a str> {
        self.entries.iter().find(|entry| entry.level == level).map(|entry| entry.message)
    }
}

impl LogLevel {
    pub fn parse(level: &str) -> Option<Self> {
        match level {
            "INFO" => Some(Self::Info),
            "WARN" => Some(Self::Warn),
            "ERROR" => Some(Self::Error),
            _ => None,
        }
    }
}

impl<'a> AlertEntry<'a> {
    pub fn from_log(entry: LogEntry<'a>) -> Option<Self> {
        Some(Self {
            level: LogLevel::parse(entry.level)?,
            message: LogMessage::normalized(entry.message),
        })
    }
}
