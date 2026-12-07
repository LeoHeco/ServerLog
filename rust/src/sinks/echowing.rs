//! `EchoWing` HTTP alert sink for serious records (`error` and above by default).

use std::{fmt::Write as _, sync::OnceLock, time::Duration};

use crate::{Entry, Error, Level, Result, Sink, layout::quote, meta, slot::Queue};

/// Posts batches to `EchoWing`'s `/api/v1/notify` HTTP endpoint; only errors and worse unless told otherwise.
#[must_use]
pub struct EchoWing {
    url: String,
    user_id: Option<String>,
    app_id: Option<String>,
    channels: Vec<String>,
    to: Vec<String>,
    urgency: Option<String>,
    min: Level,
    timeout: Duration,
    connect: bool,
    agent: OnceLock<ureq::Agent>,
}

impl EchoWing {
    /// Posts to `url`, such as `http://localhost:8080/api/v1/notify`.
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            user_id: None,
            app_id: None,
            channels: Vec::new(),
            to: Vec::new(),
            urgency: None,
            min: Level::ERROR,
            timeout: Duration::from_secs(10),
            connect: false,
            agent: OnceLock::new(),
        }
    }

    /// Sets the `X-USERID` header.
    pub fn user_id(mut self, user_id: impl Into<String>) -> Self {
        self.user_id = Some(user_id.into());
        self
    }

    /// Sets the `X-APPID` header.
    pub fn app_id(mut self, app_id: impl Into<String>) -> Self {
        self.app_id = Some(app_id.into());
        self
    }

    /// Adds a target `EchoWing` channel.
    pub fn channel(mut self, channel: impl Into<String>) -> Self {
        self.channels.push(channel.into());
        self
    }

    /// Adds a recipient override.
    pub fn to(mut self, addr: impl Into<String>) -> Self {
        self.to.push(addr.into());
        self
    }

    /// Overrides the alert urgency (`normal` or `urgent`).
    pub fn urgency(mut self, urgency: impl Into<String>) -> Self {
        self.urgency = Some(urgency.into());
        self
    }

    /// Lowest level alerted; `error` unless set.
    pub const fn level(mut self, min: Level) -> Self {
        self.min = min;
        self
    }

    /// Longest a post may take.
    pub const fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Asks `EchoWing`'s `/health` at start-up.
    pub const fn connect(mut self) -> Self {
        self.connect = true;
        self
    }

    fn agent(&self) -> &ureq::Agent {
        self.agent.get_or_init(|| {
            ureq::Agent::config_builder()
                .timeout_global(Some(self.timeout))
                .http_status_as_error(false)
                .build()
                .into()
        })
    }

    fn base(&self) -> &str {
        self.url
            .find("/api/v1/")
            .map_or(self.url.trim_end_matches('/'), |i| &self.url[..i])
    }

    /// Builds the JSON payload for `EchoWing` `/api/v1/notify`.
    #[must_use]
    pub fn body(&self, entries: &[Entry<'_>]) -> String {
        let m = meta();
        let top = entries
            .iter()
            .map(|e| e.record().level())
            .max()
            .unwrap_or(Level::ERROR);
        let n = entries.len();
        let plural = if n == 1 { "" } else { "s" };
        let title = format!(
            "[{}] {n} {} record{plural}",
            m.app,
            top.label(crate::compat())
        );
        let mut content = String::new();
        for e in entries {
            content.push_str(e.line());
            content.push('\n');
        }
        let urgency = self.urgency.as_deref().unwrap_or(if top >= Level::FATAL {
            "urgent"
        } else {
            "normal"
        });

        let mut s = String::from("{\"title\":");
        let _ = quote(&mut s, &title);
        s.push_str(",\"content\":");
        let _ = quote(&mut s, &content);
        s.push_str(",\"urgency\":");
        let _ = quote(&mut s, urgency);
        if !self.channels.is_empty() {
            s.push_str(",\"channels\":[");
            for (i, ch) in self.channels.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                let _ = quote(&mut s, ch);
            }
            s.push(']');
        }
        if !self.to.is_empty() {
            s.push_str(",\"to\":[");
            for (i, addr) in self.to.iter().enumerate() {
                if i > 0 {
                    s.push(',');
                }
                let _ = quote(&mut s, addr);
            }
            s.push(']');
        }
        s.push_str(",\"metadata\":{\"level\":");
        let _ = quote(&mut s, top.name());
        let _ = write!(s, ",\"count\":{n}");
        if !m.app.is_empty() {
            s.push_str(",\"app\":");
            let _ = quote(&mut s, &m.app);
        }
        if !m.env.is_empty() {
            s.push_str(",\"env\":");
            let _ = quote(&mut s, &m.env);
        }
        if !m.instance.is_empty() {
            s.push_str(",\"instance\":");
            let _ = quote(&mut s, &m.instance);
        }
        s.push_str("}}");
        s
    }
}

impl Sink for EchoWing {
    fn enabled(&self, level: Level, _target: &str) -> bool {
        level >= self.min
    }

    fn emit(&self, entry: &Entry<'_>) -> Result {
        self.emit_batch(std::slice::from_ref(entry))
    }

    fn emit_batch(&self, entries: &[Entry<'_>]) -> Result {
        if entries.is_empty() {
            return Ok(());
        }
        let m = meta();
        let user_id = self.user_id.as_deref().unwrap_or("serlog");
        let app_id = self
            .app_id
            .as_deref()
            .filter(|v| !v.is_empty())
            .or_else(|| (!m.app.is_empty()).then_some(m.app.as_str()))
            .unwrap_or("serlog");
        let payload = self.body(entries);
        let r = self
            .agent()
            .post(&self.url)
            .header("Content-Type", "application/json")
            .header("X-USERID", user_id)
            .header("X-APPID", app_id)
            .send(payload.as_bytes())
            .map_err(Error::other)?;
        let status = r.status();
        match status.as_u16() {
            200..=299 => Ok(()),
            429 | 500..=599 => Err(Error::other(format!("echowing answered {status}"))),
            _ => Err(Error::Rejected(format!("echowing answered {status}"))),
        }
    }

    fn ready(&self) -> Result {
        if !(self.url.starts_with("http://") || self.url.starts_with("https://")) {
            return Err(Error::Config(format!(
                "echowing url `{}` is not http or https",
                self.url
            )));
        }
        if let Some(u) = &self.urgency
            && u != "normal"
            && u != "urgent"
        {
            return Err(Error::Config(format!(
                "echowing: `urgency` takes normal or urgent, not `{u}`"
            )));
        }
        if self.url.starts_with("https://") {
            crate::tls::ensure()?;
        }
        if self.connect {
            let r = self
                .agent()
                .get(format!("{}/health", self.base()))
                .call()
                .map_err(Error::other)?;
            if !r.status().is_success() {
                return Err(Error::other(format!(
                    "echowing /health answered {}",
                    r.status()
                )));
            }
        }
        Ok(())
    }

    fn kind(&self) -> &'static str {
        "echowing"
    }

    fn queued(&self) -> Option<Queue> {
        Some(Queue::new(1024).batch(1000).wait(Duration::from_secs(60)))
    }

    #[cfg(feature = "config")]
    fn options(&self) -> Option<serde_json::Map<String, serde_json::Value>> {
        let mut m = serde_json::Map::new();
        m.insert("url".into(), self.url.clone().into());
        if let Some(u) = &self.user_id {
            m.insert("user_id".into(), u.clone().into());
        }
        if let Some(a) = &self.app_id {
            m.insert("app_id".into(), a.clone().into());
        }
        if !self.channels.is_empty() {
            m.insert(
                "channels".into(),
                self.channels
                    .iter()
                    .cloned()
                    .map(serde_json::Value::from)
                    .collect::<Vec<_>>()
                    .into(),
            );
        }
        if !self.to.is_empty() {
            m.insert(
                "to".into(),
                self.to
                    .iter()
                    .cloned()
                    .map(serde_json::Value::from)
                    .collect::<Vec<_>>()
                    .into(),
            );
        }
        if let Some(u) = &self.urgency {
            m.insert("urgency".into(), u.clone().into());
        }
        if self.timeout != Duration::from_secs(10) {
            m.insert(
                "timeout".into(),
                crate::config::units::show(self.timeout).into(),
            );
        }
        if self.connect {
            m.insert("connect".into(), true.into());
        }
        Some(m)
    }
}
