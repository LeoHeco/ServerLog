use chrono::{DateTime, Local};
use colored::*;
use log::{Level, Log, Metadata, Record};
use std::io::{self, Write};

#[derive(Debug, Clone)]
pub struct ConsoleConfig {
    pub enabled: bool,
    pub log_level: Level,
    pub log_type: String, // "TEXT" 或 "JSON"
    pub log_color: bool,
    pub log_time: bool,
    pub log_meta: bool,
    pub app_name: String,
    pub app_env: Option<String>,
    pub instance_id: Option<String>,
}

pub struct ConsoleLogger {
    config: ConsoleConfig,
}

impl ConsoleLogger {
    pub fn new(config: ConsoleConfig) -> Self {
        Self { config }
    }

    pub fn should_log(&self, record: &Record) -> bool {
        if !self.config.enabled {
            return false;
        }
        record.level() <= self.config.log_level
    }

    fn format_timestamp(&self) -> String {
        if !self.config.log_time {
            return String::new();
        }
        let now: DateTime<Local> = Local::now();
        now.format("%Y-%m-%d %H:%M:%S%.3f").to_string()
    }

    fn get_level_color(&self, level: Level) -> Color {
        match level {
            Level::Trace => Color::Cyan,
            Level::Debug => Color::Magenta,
            Level::Info => Color::Green,
            Level::Warn => Color::Yellow,
            Level::Error => Color::Red,
        }
    }

    fn build_meta_string(&self) -> String {
        if !self.config.log_meta {
            return String::new();
        }

        let mut parts = Vec::new();
        parts.push(self.config.app_name.clone());

        if let Some(env) = &self.config.app_env {
            parts.push(env.clone());
        }

        if let Some(id) = &self.config.instance_id {
            parts.push(id.clone());
        }

        parts.join("|")
    }

    fn format_text(&self, record: &Record) -> String {
        let timestamp = if self.config.log_time {
            format!("{} ", self.format_timestamp())
        } else {
            String::new()
        };

        let meta = if self.config.log_meta {
            let meta_str = self.build_meta_string();
            if !meta_str.is_empty() {
                format!("[{}] ", meta_str)
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        // 获取位置信息
        let location = record
            .file()
            .map(|file| {
                record.line()
                    .map(|line| format!("{}:{}", file, line))
                    .unwrap_or_else(|| file.to_string())
            })
            .unwrap_or_default();

        let location_str = if !location.is_empty() {
            format!(" ({})", location)
        } else {
            String::new()
        };

        let level_str = format!("{:5}", record.level());
        let target_str = record.target();
        let message_str = format!("{}", record.args());

        // 使用 colored crate 处理颜色
        if self.config.log_color {
            let color = self.get_level_color(record.level());

            // 对各个部分应用颜色
            let timestamp_colored = if !timestamp.is_empty() {
                timestamp.truecolor(100, 100, 100).to_string()
            } else {
                String::new()
            };

            let level_colored = level_str.color(color).bold().to_string();
            let meta_colored = if !meta.is_empty() {
                meta.truecolor(150, 150, 150).to_string()
            } else {
                String::new()
            };

            let location_colored = if !location_str.is_empty() {
                location_str.truecolor(120, 120, 120).to_string()
            } else {
                String::new()
            };

            let target_colored = target_str.truecolor(180, 180, 180).to_string();

            format!(
                "{}{}{}{}{}: {}\n",
                timestamp_colored,
                level_colored,
                meta_colored,
                location_colored,
                target_colored,
                message_str
            )
        } else {
            format!(
                "{}{}{}{}{}: {}\n",
                timestamp, level_str, meta, location_str, target_str, message_str
            )
        }
    }

    fn format_json(&self, record: &Record) -> String {
        use serde_json::json;

        let mut json_obj = json!({
            "level": record.level().to_string(),
            "message": format!("{}", record.args()),
            "target": record.target(),
        });

        // 添加可选字段
        if self.config.log_time {
            json_obj["timestamp"] = json!(self.format_timestamp());
        }

        if self.config.log_meta {
            let meta = self.build_meta_string();
            if !meta.is_empty() {
                json_obj["meta"] = json!(meta);
            }
        }

        // 添加位置信息
        if let Some(file) = record.file() {
            json_obj["file"] = json!(file);
            if let Some(line) = record.line() {
                json_obj["line"] = json!(line);
            }
        }

        if let Some(module_path) = record.module_path() {
            json_obj["module"] = json!(module_path);
        }

        // 格式化 JSON 并添加换行
        serde_json::to_string(&json_obj).unwrap_or_default() + "\n"
    }
}

impl Log for ConsoleLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.config.log_level
    }

    fn log(&self, record: &Record) {
        if !self.should_log(record) {
            return;
        }

        let output = match self.config.log_type.to_uppercase().as_str() {
            "JSON" => self.format_json(record),
            _ => self.format_text(record),
        };

        // 选择输出流
        match record.level() {
            Level::Error => {
                let stderr = io::stderr();
                let mut handle = stderr.lock();
                let _ = write!(handle, "{}", output);
            }
            _ => {
                let stdout = io::stdout();
                let mut handle = stdout.lock();
                let _ = write!(handle, "{}", output);
            }
        }
    }

    fn flush(&self) {
        let _ = io::stdout().flush();
        let _ = io::stderr().flush();
    }
}

impl ConsoleConfig {
    /// 从通用的 app 配置创建 console 配置
    pub fn from_app_config(
        app_config: &crate::config::AppConfig,
        console_config: &crate::config::ConsoleConfig,
    ) -> Self {
        // 使用 meta 模块的 LogLevel 转换
        let log_level: crate::meta::LogLevel = console_config.level.clone().into();
        let log_level: Level = log_level.into();

        Self {
            enabled: console_config.enabled,
            log_level,
            log_type: console_config.log_type.clone(),
            log_color: console_config.color,
            log_time: app_config.time,
            log_meta: !app_config.meta.is_empty(),
            app_name: app_config.name.clone(),
            app_env: Some(app_config.env.clone()),
            instance_id: if app_config.instance_id.is_empty() {
                None
            } else {
                Some(app_config.instance_id.clone())
            },
        }
    }
}