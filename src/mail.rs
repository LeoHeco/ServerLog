use chrono::Local;
use log::{Level, Log, Metadata, Record};
use std::io;
use std::sync::mpsc;
use std::thread;

use lettre::message::header::ContentType;

const EMAIL_TEMPLATE: &str = include_str!("../templates/mail.html");

#[derive(Debug, Clone)]
pub struct MailConfig {
    pub enabled: bool,
    pub log_level: Level,
    pub log_time: bool,
    pub log_meta: bool,
    pub app_name: String,
    pub app_env: Option<String>,
    pub instance_id: Option<String>,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_username: String,
    pub smtp_password: String,
    pub use_tls: bool,
    pub default_from: String,
    pub recipients: Vec<String>,
}

pub struct MailLogger {
    config: MailConfig,
    sender: Option<mpsc::Sender<(RecordData, MailConfig)>>,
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

impl MailLogger {
    pub fn new(config: MailConfig) -> io::Result<Self> {
        let sender = if config.enabled {
            let (sender, receiver) = mpsc::channel::<(RecordData, MailConfig)>();

            thread::spawn(move || {
                for (record_data, mail_config) in receiver {
                    Self::send_email(&mail_config, &record_data).unwrap();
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

    fn send_email(config: &MailConfig, record_data: &RecordData) -> anyhow::Result<()> {
        use lettre::{
            Message, SmtpTransport, Transport, transport::smtp::authentication::Credentials,
        };

        let html_content = Self::generate_html_static(config, record_data);

        let subject = format!("ServerLog - {} - {}", record_data.level, config.app_name);

        let from_address: lettre::Address = config.default_from.parse().unwrap();

        let mut to_addresses: Vec<lettre::Address> = Vec::new();
        for recipient in &config.recipients {
            to_addresses.push(recipient.parse().unwrap());
        }

        for to_address in &to_addresses {
            let email = Message::builder()
                .from(from_address.clone().into())
                .to(to_address.clone().into())
                .subject(&subject)
                .header(ContentType::TEXT_HTML)
                .body(html_content.clone())
                .unwrap();

            let creds =
                Credentials::new(config.smtp_username.clone(), config.smtp_password.clone());

            let mailer = if config.use_tls {
                SmtpTransport::relay(&config.smtp_host)
                    .unwrap()
                    .port(config.smtp_port)
                    .credentials(creds.clone())
                    .build()
            } else {
                SmtpTransport::builder_dangerous(&config.smtp_host)
                    .port(config.smtp_port)
                    .credentials(creds.clone())
                    .build()
            };

            mailer.send(&email).unwrap();
        }

        Ok(())
    }

    fn generate_html_static(config: &MailConfig, record_data: &RecordData) -> String {
        let (header_color, level_color) = match record_data.level {
            Level::Trace => ("#4a86e8", "#4a86e8"),
            Level::Debug => ("#9fc5e8", "#9fc5e8"),
            Level::Info => ("#6aa84f", "#6aa84f"),
            Level::Warn => ("#ff9900", "#ff9900"),
            Level::Error => ("#cc0000", "#cc0000"),
        };

        let send_time = Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let mut meta_rows = String::new();

        if config.log_meta {
            if let Some(ref module_path) = record_data.module_path {
                meta_rows.push_str(&format!(
                    "<tr><th>模块路径</th><td><pre>{}</pre></td></tr>",
                    html_escape::encode_text(module_path)
                ));
            }

            meta_rows.push_str(&format!(
                "<tr><th>目标</th><td><pre>{}</pre></td></tr>",
                html_escape::encode_text(&record_data.target)
            ));
        }

        if config.log_time {
            meta_rows.push_str(&format!(
                "<tr><th>时间戳</th><td><pre>{}</pre></td></tr>",
                send_time
            ));
        }

        let meta_html = if !meta_rows.is_empty() {
            format!(
                r#"<h3>📊 元数据</h3>
                <table class="meta-table">{}</table>"#,
                meta_rows
            )
        } else {
            String::new()
        };

        let location_info = if let Some(ref file) = record_data.file {
            let location = if let Some(line) = record_data.line {
                format!("{}:{}", file, line)
            } else {
                file.clone()
            };

            format!(
                r#"<h3>📍 位置信息</h3>
                <table class="meta-table">
                    <tr><th>文件位置</th><td><pre>{}</pre></td></tr>
                </table>"#,
                html_escape::encode_text(&location)
            )
        } else {
            String::new()
        };

        EMAIL_TEMPLATE
            .replace("{{ level }}", &record_data.level.to_string())
            .replace("{{ app_name }}", &config.app_name)
            .replace("{{ header_color }}", header_color)
            .replace("{{ level_color }}", level_color)
            .replace(
                "{{ message }}",
                &html_escape::encode_text(&record_data.message),
            )
            .replace("{{ send_time }}", &send_time)
            .replace("{{ meta_html }}", &meta_html)
            .replace("{{ location_info }}", &location_info)
            .replace(
                "{{ app_env }}",
                &config.app_env.as_deref().unwrap_or("unknown"),
            )
            .replace(
                "{{ instance_id }}",
                &config.instance_id.as_deref().unwrap_or("default"),
            )
            .replace(
                "{{ level|lower }}",
                &record_data.level.to_string().to_lowercase(),
            )
    }
}

impl Log for MailLogger {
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

impl MailConfig {
    pub fn from_app_config(
        app_config: &crate::config::AppConfig,
        email_config: &crate::config::EmailConfig,
        smtp_config: &crate::config::SMTPConfig,
    ) -> Self {
        let log_level: crate::meta::LogLevel = email_config.level.clone().into();
        let log_level: Level = log_level.into();

        Self {
            enabled: email_config.enabled,
            log_level,
            log_time: app_config.time,
            log_meta: !app_config.meta.is_empty(),
            app_name: app_config.name.clone(),
            app_env: Some(app_config.env.clone()),
            instance_id: if app_config.instance_id.is_empty() {
                None
            } else {
                Some(app_config.instance_id.clone())
            },
            smtp_host: smtp_config.host.clone(),
            smtp_port: smtp_config.port,
            smtp_username: smtp_config.username.clone(),
            smtp_password: smtp_config.password.clone(),
            use_tls: smtp_config.tls,
            default_from: smtp_config.default_from.clone(),
            recipients: smtp_config.recipients.clone(),
        }
    }
}
