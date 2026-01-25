use log::Level;

#[derive(Debug, Clone)]
pub struct LogLevel(pub Level);

impl From<String> for LogLevel {
    fn from(s: String) -> Self {
        match s.as_str().to_uppercase().as_str() {
            "TRACE" => LogLevel(Level::Trace),
            "DEBUG" => LogLevel(Level::Debug),
            "INFO" => LogLevel(Level::Info),
            "WARN" => LogLevel(Level::Warn),
            "ERROR" => LogLevel(Level::Error),
            _ => LogLevel(Level::Info),
        }
    }
}

impl From<&str> for LogLevel {
    fn from(s: &str) -> Self {
        match s.to_uppercase().as_str() {
            "TRACE" => LogLevel(Level::Trace),
            "DEBUG" => LogLevel(Level::Debug),
            "INFO" => LogLevel(Level::Info),
            "WARN" => LogLevel(Level::Warn),
            "ERROR" => LogLevel(Level::Error),
            _ => LogLevel(Level::Info),
        }
    }
}

impl From<LogLevel> for Level {
    fn from(log_level: LogLevel) -> Self {
        log_level.0
    }
}