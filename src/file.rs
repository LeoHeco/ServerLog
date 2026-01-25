use chrono::{DateTime, Local};
use log::{Level, Log, Metadata, Record};
use serde_json::json;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct FileConfig {
    pub enabled: bool,
    pub log_level: Level,
    pub log_type: String, // "TEXT" 或 "JSON"
    pub log_time: bool,
    pub log_meta: bool,
    pub app_name: String,
    pub app_env: Option<String>,
    pub instance_id: Option<String>,
    pub path: String,
}

pub struct FileLogger {
    config: FileConfig,
    file_handle: Option<File>,
}

impl FileLogger {
    pub fn new(config: FileConfig) -> io::Result<Self> {
        let mut logger = Self {
            config,
            file_handle: None,
        };

        if logger.config.enabled {
            logger.ensure_file()?;
            logger.open_file()?;
        }

        Ok(logger)
    }

    /// 确保日志目录和文件存在
    fn ensure_file(&self) -> io::Result<()> {
        let path = Path::new(&self.config.path);

        // 创建目录（如果不存在）
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        // 创建文件（如果不存在）
        if !path.exists() {
            File::create(path)?;
        }

        Ok(())
    }

    /// 打开日志文件
    fn open_file(&mut self) -> io::Result<()> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.config.path)?;

        self.file_handle = Some(file);
        Ok(())
    }

    /// 判断是否应该记录这条日志
    pub fn should_log(&self, record: &Record) -> bool {
        if !self.config.enabled || self.file_handle.is_none() {
            return false;
        }
        record.level() <= self.config.log_level
    }

    /// 格式化时间戳
    fn format_timestamp(&self) -> String {
        if !self.config.log_time {
            return String::new();
        }
        let now: DateTime<Local> = Local::now();
        now.format("%Y-%m-%d %H:%M:%S").to_string()
    }

    /// 构建元数据字符串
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

    /// 格式化文本日志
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

        format!(
            "[{}] {}{}{}{}: {}\n",
            level_str, timestamp, meta, location_str, target_str, message_str
        )
    }

    /// 格式化 JSON 日志
    fn format_json(&self, record: &Record) -> String {
        let mut json_obj = json!({
            "level": record.level().to_string(),
            "message": format!("{}", record.args()),
            "target": record.target(),
        });

        // 添加可选字段
        if self.config.log_time {
            json_obj["time"] = json!(self.format_timestamp());
        }

        if self.config.log_meta {
            let meta_str = self.build_meta_string();
            if !meta_str.is_empty() {
                json_obj["meta"] = json!(meta_str);
            }
        }

        // 添加应用信息
        if !self.config.app_name.is_empty() {
            json_obj["name"] = json!(self.config.app_name);
        }

        if let Some(env) = &self.config.app_env {
            json_obj["env"] = json!(env);
        }

        if let Some(instance_id) = &self.config.instance_id {
            json_obj["instance_id"] = json!(instance_id);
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

    /// 关闭日志文件
    pub fn close(&mut self) -> io::Result<()> {
        if let Some(file) = &mut self.file_handle {
            file.flush()?;
            self.file_handle = None;
        }
        Ok(())
    }
}

impl Log for FileLogger {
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

        // 写入文件
        if let Some(file) = &self.file_handle {
            if let Ok(mut cloned_file) = file.try_clone() {
                if let Err(e) = write!(cloned_file, "{}", output) {
                    eprintln!("Failed to write to log file: {}", e);
                }
                if let Err(e) = cloned_file.flush() {
                    eprintln!("Failed to flush log file: {}", e);
                }
            }
        }
    }

    fn flush(&self) {
        if let Some(file) = &self.file_handle {
            let _ = file.try_clone().and_then(|mut f| f.flush());
        }
    }
}

impl Drop for FileLogger {
    fn drop(&mut self) {
        let _ = self.close();
    }
}

impl FileConfig {
    /// 从通用的 app 配置创建 file 配置
    pub fn from_app_config(
        app_config: &crate::config::AppConfig,
        file_config: &crate::config::FileConfig,
    ) -> Self {
        // 使用 meta 模块的 LogLevel 转换
        let log_level: crate::meta::LogLevel = file_config.level.clone().into();
        let log_level: Level = log_level.into();

        Self {
            enabled: file_config.enabled,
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
            path: file_config.path.clone(),
        }
    }
}
