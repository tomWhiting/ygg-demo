/// Log level for the application.
pub enum Level {
    Debug,
    Info,
    Warn,
    Error,
}

/// Initializes logging at the given level.
pub fn init(level: Level) {
    let level_str = match level {
        Level::Debug => "DEBUG",
        Level::Info => "INFO",
        Level::Warn => "WARN",
        Level::Error => "ERROR",
    };
    eprintln!("[{level_str}] logging initialized");
}

/// Logs a message at the given level.
pub fn log(level: Level, message: &str) {
    let prefix = match level {
        Level::Debug => "DBG",
        Level::Info => "INF",
        Level::Warn => "WRN",
        Level::Error => "ERR",
    };
    eprintln!("[{prefix}] {message}");
}
