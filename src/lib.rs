mod alloy;
mod config;
mod console;
mod file;
mod mail;
mod meta;

use log::{Log, Metadata, Record};
use once_cell::sync::{Lazy, OnceCell};
use std::io;
use std::sync::{Arc, Mutex, RwLock};

static LOGGER: OnceCell<Arc<RwLock<ServerLog>>> = OnceCell::new();

static GLOBAL_CONFIG: Lazy<Mutex<config::Config>> = Lazy::new(|| {
    Mutex::new(config::Config::load_embedded().unwrap_or_else(|_| config::Config::load().unwrap()))
});

struct ServerLog {
    console_logger: Option<console::ConsoleLogger>,
    file_logger: Option<file::FileLogger>,
    mail_logger: Option<mail::MailLogger>,
    alloy_logger: Option<alloy::AlloyLogger>,
}

impl ServerLog {
    fn new() -> io::Result<Self> {
        let config = GLOBAL_CONFIG.lock().unwrap().clone();

        let console_logger = if config.console.enabled {
            let console_config =
                console::ConsoleConfig::from_app_config(&config.app, &config.console);
            Some(console::ConsoleLogger::new(console_config))
        } else {
            None
        };

        let file_logger = if config.file.enabled {
            let file_config = file::FileConfig::from_app_config(&config.app, &config.file);
            Some(file::FileLogger::new(file_config)?)
        } else {
            None
        };

        let mail_logger = if config.email.enabled {
            let mail_config =
                mail::MailConfig::from_app_config(&config.app, &config.email, &config.smtp);
            Some(mail::MailLogger::new(mail_config)?)
        } else {
            None
        };

        let alloy_logger = if config.alloy.enabled {
            let alloy_config = alloy::AlloyConfig::from_app_config(&config.app, &config.alloy);
            Some(alloy::AlloyLogger::new(alloy_config)?)
        } else {
            None
        };

        Ok(Self {
            console_logger,
            file_logger,
            mail_logger,
            alloy_logger,
        })
    }

    fn recreate_from_config(config: &config::Config) -> io::Result<Self> {
        let console_logger = if config.console.enabled {
            let console_config =
                console::ConsoleConfig::from_app_config(&config.app, &config.console);
            Some(console::ConsoleLogger::new(console_config))
        } else {
            None
        };

        let file_logger = if config.file.enabled {
            let file_config = file::FileConfig::from_app_config(&config.app, &config.file);
            Some(file::FileLogger::new(file_config)?)
        } else {
            None
        };

        let mail_logger = if config.email.enabled {
            let mail_config =
                mail::MailConfig::from_app_config(&config.app, &config.email, &config.smtp);
            Some(mail::MailLogger::new(mail_config)?)
        } else {
            None
        };

        let alloy_logger = if config.alloy.enabled {
            let alloy_config = alloy::AlloyConfig::from_app_config(&config.app, &config.alloy);
            Some(alloy::AlloyLogger::new(alloy_config)?)
        } else {
            None
        };

        Ok(Self {
            console_logger,
            file_logger,
            mail_logger,
            alloy_logger,
        })
    }

    pub fn with_config_update<F>(update_fn: F) -> io::Result<()>
    where
        F: FnOnce(&mut config::Config),
    {
        let mut config_guard = GLOBAL_CONFIG.lock().unwrap();
        update_fn(&mut config_guard);

        if let Some(logger_arc) = LOGGER.get() {
            let mut logger_guard = logger_arc.write().unwrap();
            *logger_guard = ServerLog::recreate_from_config(&config_guard)?;
        }

        Ok(())
    }
}

impl Log for ServerLog {
    fn enabled(&self, _metadata: &Metadata) -> bool {
        true
    }

    fn log(&self, record: &Record) {
        if let Some(ref console_logger) = self.console_logger {
            console_logger.log(record);
        }

        if let Some(ref file_logger) = self.file_logger {
            file_logger.log(record);
        }

        if let Some(ref mail_logger) = self.mail_logger {
            mail_logger.log(record);
        }

        if let Some(ref alloy_logger) = self.alloy_logger {
            alloy_logger.log(record);
        }
    }

    fn flush(&self) {
        if let Some(ref console_logger) = self.console_logger {
            console_logger.flush();
        }

        if let Some(ref file_logger) = self.file_logger {
            file_logger.flush();
        }

        if let Some(ref mail_logger) = self.mail_logger {
            mail_logger.flush();
        }

        if let Some(ref alloy_logger) = self.alloy_logger {
            alloy_logger.flush();
        }
    }
}

pub fn init_logger() -> io::Result<()> {
    let server_log = Arc::new(RwLock::new(ServerLog::new()?));

    LOGGER
        .set(server_log.clone())
        .map_err(|_| io::Error::new(io::ErrorKind::Other, "Logger already initialized"))?;

    struct LoggerWrapper(Arc<RwLock<ServerLog>>);

    impl Log for LoggerWrapper {
        fn enabled(&self, metadata: &Metadata) -> bool {
            self.0.read().unwrap().enabled(metadata)
        }

        fn log(&self, record: &Record) {
            self.0.read().unwrap().log(record)
        }

        fn flush(&self) {
            self.0.read().unwrap().flush()
        }
    }

    log::set_max_level(LevelFilter::Trace);
    log::set_logger(Box::leak(Box::new(LoggerWrapper(server_log))))
        .map_err(|e| io::Error::new(io::ErrorKind::Other, format!("{}", e)))?;

    Ok(())
}

pub fn get_config() -> config::Config {
    GLOBAL_CONFIG.lock().unwrap().clone()
}

pub fn set_app_name(app_name: &str) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_app_name(app_name))
}

pub fn set_console_enabled(enabled: bool) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_console_enabled(enabled))
}

pub fn set_console_level(level: &str) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_console_level(level))
}

pub fn set_file_enabled(enabled: bool) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_file_enabled(enabled))
}

pub fn set_file_path(path: &str) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_file_path(path))
}

pub fn set_email_enabled(enabled: bool) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_email_enabled(enabled))
}

pub fn add_email_recipient(recipient: &str) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.add_smtp_recipient(recipient))
}

pub fn set_alloy_enabled(enabled: bool) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_alloy_enabled(enabled))
}

pub fn set_alloy_url(url: &str) -> io::Result<()> {
    ServerLog::with_config_update(|config| config.set_alloy_url(url))
}

pub fn setup() -> io::Result<()> {
    init_logger()
}

pub use crate::config::Config;
pub use crate::meta::LogLevel;
pub use log::{Level, LevelFilter, debug, error, info, log, trace, warn};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_logger_sync() {
        init_logger().unwrap();

        set_app_name("Server Log for Rust").unwrap();

        trace!("这是一条 TRACE 级别日志");
        debug!("这是一条 DEBUG 级别日志");
        info!("这是一条 INFO 级别日志");
        warn!("这是一条 WARN 级别日志");
        error!("这是一条 ERROR 级别日志");

        std::thread::sleep(std::time::Duration::from_secs(15));
    }
}
