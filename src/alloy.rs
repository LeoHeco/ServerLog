use chrono::Local;
use log::{Level, Log, Metadata, Record};
use serde_json::json;
use std::io;
use std::thread;
use std::time::Duration;

#[derive(Debug, Clone)]
pub struct AlloyConfig {
    pub enabled: bool,
    pub log_level: Level,
    pub log_type: String,
    pub log_time: bool,
    pub log_meta: bool,
    pub app_name: String,
    pub app_env: Option<String>,
    pub instance_id: Option<String>,
    pub url: String,
    pub retry_times: u32,
    pub retry_delay: f32,
}

pub struct AlloyLogger {
    config: AlloyConfig,
    sender: Option<std::sync::mpsc::Sender<(RecordData, AlloyConfig)>>,
}

#[derive(Debug, Clone)]
struct RecordData {
    level: Level,
    message: String,
    target: String,
    module_path: Option<String>,
    file: Option<String>,
    line: Option<u32>,
}

impl From<&Record<'_>> for RecordData {
    fn from(record: &Record) -> Self {
        RecordData {
            level: record.level(),
            message: format!("{}", record.args()),
            target: record.target().to_string(),
            module_path: record.module_path().map(|s| s.to_string()),
            file: record.file().map(|s| s.to_string()),
            line: record.line(),
        }
    }
}

impl AlloyLogger {
    pub fn new(config: AlloyConfig) -> io::Result<Self> {
        let sender = if config.enabled {
            let (sender, receiver) = std::sync::mpsc::channel::<(RecordData, AlloyConfig)>();

            thread::spawn(move || {
                for (record_data, alloy_config) in receiver {
                    Self::send_to_alloy(&alloy_config, &record_data).unwrap();
                }
            });

            Some(sender)
        } else {
            None
        };

        Ok(Self { config, sender })
    }

    fn should_log(&self, record: &Record) -> bool {
        if !self.config.enabled || self.sender.is_none() {
            return false;
        }
        record.level() <= self.config.log_level
    }

    fn send_to_alloy(config: &AlloyConfig, record_data: &RecordData) -> anyhow::Result<()> {
        use reqwest::blocking::Client;

        let timestamp_ns = chrono::Utc::now().timestamp_nanos_opt().unwrap();
        let log_line = Self::format_log_line_static(config, record_data);

        let labels = json!({
            "job": config.app_name,
            "level": record_data.level.to_string().to_lowercase(),
        });

        let payload = json!({
            "streams": [{
                "stream": labels,
                "values": [[
                    timestamp_ns.to_string(),
                    log_line
                ]]
            }]
        });

        let client = Client::new();

        for attempt in 0..config.retry_times {
            match client
                .post(&config.url)
                .json(&payload)
                .header("Content-Type", "application/json")
                .timeout(Duration::from_secs(10))
                .send()
            {
                Ok(response) => {
                    if response.status().is_success() {
                        return Ok(());
                    } else {
                        let _ = response.text();
                    }
                }
                Err(_) => {}
            }

            if attempt < config.retry_times - 1 {
                thread::sleep(Duration::from_secs_f32(config.retry_delay));
            }
        }

        Err(anyhow::anyhow!(
            "Failed to send log to Alloy after {} attempts",
            config.retry_times
        ))
    }

    fn format_log_line_static(config: &AlloyConfig, record_data: &RecordData) -> String {
        match config.log_type.to_uppercase().as_str() {
            "JSON" => Self::format_json_static(config, record_data),
            _ => Self::format_text_static(config, record_data),
        }
    }

    fn format_text_static(config: &AlloyConfig, record_data: &RecordData) -> String {
        let timestamp = if config.log_time {
            format!("{} ", Local::now().format("%Y-%m-%d %H:%M:%S"))
        } else {
            String::new()
        };

        let meta = if config.log_meta {
            let mut parts = Vec::new();
            parts.push(config.app_name.clone());

            if let Some(env) = &config.app_env {
                parts.push(env.clone());
            }

            if let Some(id) = &config.instance_id {
                parts.push(id.clone());
            }

            let meta_str = parts.join("|");
            if !meta_str.is_empty() {
                format!("[{}] ", meta_str)
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let location = if let Some(ref file) = record_data.file {
            if let Some(line) = record_data.line {
                format!("{}:{}", file, line)
            } else {
                file.clone()
            }
        } else {
            String::new()
        };

        let location_str = if !location.is_empty() {
            format!(" ({})", location)
        } else {
            String::new()
        };

        format!(
            "[{}] {}{}{}: {}",
            record_data.level, timestamp, meta, location_str, record_data.message
        )
    }

    fn format_json_static(config: &AlloyConfig, record_data: &RecordData) -> String {
        let mut json_obj = json!({
            "level": record_data.level.to_string(),
            "message": record_data.message,
            "target": record_data.target,
        });

        if config.log_time {
            json_obj["timestamp"] = json!(Local::now().format("%Y-%m-%d %H:%M:%S").to_string());
        }

        if config.log_meta {
            let mut parts = Vec::new();
            parts.push(config.app_name.clone());

            if let Some(env) = &config.app_env {
                parts.push(env.clone());
            }

            if let Some(id) = &config.instance_id {
                parts.push(id.clone());
            }

            let meta_str = parts.join("|");
            if !meta_str.is_empty() {
                json_obj["meta"] = json!(meta_str);
            }
        }

        if !config.app_name.is_empty() {
            json_obj["app_name"] = json!(config.app_name);
        }

        if let Some(env) = &config.app_env {
            json_obj["app_env"] = json!(env);
        }

        if let Some(instance_id) = &config.instance_id {
            json_obj["instance_id"] = json!(instance_id);
        }

        if let Some(module_path) = &record_data.module_path {
            json_obj["module_path"] = json!(module_path);
        }

        if let Some(file) = &record_data.file {
            json_obj["file"] = json!(file);
            if let Some(line) = record_data.line {
                json_obj["line"] = json!(line);
            }
        }

        serde_json::to_string(&json_obj).unwrap()
    }
}

impl Log for AlloyLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.config.log_level
    }

    fn log(&self, record: &Record) {
        if !self.should_log(record) {
            return;
        }

        if let Some(ref sender) = self.sender {
            let record_data = RecordData::from(record);
            let config = self.config.clone();

            sender.send((record_data, config)).unwrap();
        }
    }

    fn flush(&self) {}
}

impl AlloyConfig {
    pub fn from_app_config(
        app_config: &crate::config::AppConfig,
        alloy_config: &crate::config::AlloyConfig,
    ) -> Self {
        let log_level: crate::meta::LogLevel = alloy_config.level.clone().into();
        let log_level: Level = log_level.into();

        Self {
            enabled: alloy_config.enabled,
            log_level,
            log_type: app_config.log_type.clone(),
            log_time: app_config.time,
            log_meta: !app_config.meta.is_empty(),
            app_name: app_config.name.clone(),
            app_env: Some(app_config.env.clone()),
            instance_id: if app_config.instance_id.is_empty() {
                None
            } else {
                Some(app_config.instance_id.clone())
            },
            url: alloy_config.url.clone(),
            retry_times: alloy_config.retry_times,
            retry_delay: alloy_config.retry_delay,
        }
    }
}
