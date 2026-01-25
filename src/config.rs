use serde::{Deserialize, Serialize};
use serde_yaml;

const DEFAULT_CONFIG: &str = include_str!("../Config.yaml");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct Config {
    pub app: AppConfig,
    pub console: ConsoleConfig,
    pub file: FileConfig,
    pub alloy: AlloyConfig,
    pub email: EmailConfig,
    #[serde(rename = "SMTP")]
    pub smtp: SMTPConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AppConfig {
    pub name: String,
    pub env: String,
    #[serde(rename = "Type")]
    pub log_type: String,
    pub time: bool,
    pub meta: String,
    pub level: String,
    #[serde(rename = "InstanceId")]
    pub instance_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct ConsoleConfig {
    pub enabled: bool,
    pub level: String,
    #[serde(rename = "Type")]
    pub log_type: String,
    pub color: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct FileConfig {
    pub enabled: bool,
    pub level: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct AlloyConfig {
    pub enabled: bool,
    pub level: String,
    pub url: String,
    #[serde(rename = "RetryTimes")]
    pub retry_times: u32,
    #[serde(rename = "RetryDelay")]
    pub retry_delay: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct EmailConfig {
    pub enabled: bool,
    pub level: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
pub struct SMTPConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    #[serde(rename = "TLS")]
    pub tls: bool,
    #[serde(rename = "DefaultFrom")]
    pub default_from: String,
    pub recipients: Vec<String>,
}

impl Config {
    pub fn load_embedded() -> Result<Self, Box<dyn std::error::Error>> {
        let config: Config = serde_yaml::from_str(DEFAULT_CONFIG)?;
        Ok(config)
    }

    pub fn load() -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_embedded()
    }

    pub fn load_from_file(path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        use std::fs;
        let config_content = fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&config_content)?;
        Ok(config)
    }

    pub fn load_from_str(content: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let config: Config = serde_yaml::from_str(content)?;
        Ok(config)
    }

    pub fn set_app_name(&mut self, name: &str) {
        self.app.name = name.to_string();
    }

    pub fn set_app_env(&mut self, env: &str) {
        self.app.env = env.to_string();
    }

    pub fn set_app_log_type(&mut self, log_type: &str) {
        self.app.log_type = log_type.to_string();
    }

    pub fn set_app_time(&mut self, time: bool) {
        self.app.time = time;
    }

    pub fn set_app_meta(&mut self, meta: &str) {
        self.app.meta = meta.to_string();
    }

    pub fn set_app_level(&mut self, level: &str) {
        self.app.level = level.to_string();
    }

    pub fn set_app_instance_id(&mut self, instance_id: &str) {
        self.app.instance_id = instance_id.to_string();
    }

    pub fn set_console_enabled(&mut self, enabled: bool) {
        self.console.enabled = enabled;
    }

    pub fn set_console_level(&mut self, level: &str) {
        self.console.level = level.to_string();
    }

    pub fn set_console_log_type(&mut self, log_type: &str) {
        self.console.log_type = log_type.to_string();
    }

    pub fn set_console_color(&mut self, color: bool) {
        self.console.color = color;
    }

    pub fn set_file_enabled(&mut self, enabled: bool) {
        self.file.enabled = enabled;
    }

    pub fn set_file_level(&mut self, level: &str) {
        self.file.level = level.to_string();
    }

    pub fn set_file_path(&mut self, path: &str) {
        self.file.path = path.to_string();
    }

    pub fn set_alloy_enabled(&mut self, enabled: bool) {
        self.alloy.enabled = enabled;
    }

    pub fn set_alloy_level(&mut self, level: &str) {
        self.alloy.level = level.to_string();
    }

    pub fn set_alloy_url(&mut self, url: &str) {
        self.alloy.url = url.to_string();
    }

    pub fn set_alloy_retry_times(&mut self, retry_times: u32) {
        self.alloy.retry_times = retry_times;
    }

    pub fn set_alloy_retry_delay(&mut self, retry_delay: f32) {
        self.alloy.retry_delay = retry_delay;
    }

    pub fn set_email_enabled(&mut self, enabled: bool) {
        self.email.enabled = enabled;
    }

    pub fn set_email_level(&mut self, level: &str) {
        self.email.level = level.to_string();
    }

    pub fn set_smtp_host(&mut self, host: &str) {
        self.smtp.host = host.to_string();
    }

    pub fn set_smtp_port(&mut self, port: u16) {
        self.smtp.port = port;
    }

    pub fn set_smtp_username(&mut self, username: &str) {
        self.smtp.username = username.to_string();
    }

    pub fn set_smtp_password(&mut self, password: &str) {
        self.smtp.password = password.to_string();
    }

    pub fn set_smtp_tls(&mut self, tls: bool) {
        self.smtp.tls = tls;
    }

    pub fn set_smtp_default_from(&mut self, default_from: &str) {
        self.smtp.default_from = default_from.to_string();
    }

    pub fn set_smtp_recipients(&mut self, recipients: Vec<String>) {
        self.smtp.recipients = recipients;
    }

    pub fn add_smtp_recipient(&mut self, recipient: &str) {
        self.smtp.recipients.push(recipient.to_string());
    }

    // 便捷方法：从嵌入式配置创建新配置
    pub fn from_embedded() -> Result<Self, Box<dyn std::error::Error>> {
        Self::load_embedded()
    }

    // 便捷方法：创建应用名称不同的配置
    pub fn with_app_name(name: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::load_embedded()?;
        config.set_app_name(name);
        Ok(config)
    }
}
