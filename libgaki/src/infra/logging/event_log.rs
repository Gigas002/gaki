use crate::infra::logging::LaunchSession;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

/// How serious an event is.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogLevel {
    /// Detail for debugging.
    Debug,
    /// Normal progress.
    Info,
    /// Something unexpected the launch went on from.
    Warn,
    /// A failure.
    Error,
}

/// One event of a launch, as `events.toml` keeps it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEvent {
    /// When it happened (Unix seconds).
    pub timestamp: u64,
    /// How serious it is.
    pub level: LogLevel,
    /// What kind of event (`stage_start`, `launch_start`, ...).
    pub event_type: String,
    /// What happened, in words.
    pub message: String,
    /// The stage it happened in.
    pub stage: Option<String>,
    /// Details, by name, with secrets redacted.
    #[serde(default)]
    pub metadata: HashMap<String, String>,
}

/// `events.toml` as read back: every `[[event]]`, oldest first.
#[derive(Debug, Default, Deserialize)]
pub struct EventLog {
    /// The events.
    #[serde(default)]
    pub event: Vec<LogEvent>,
}

impl EventLog {
    /// Read `events.toml`'s text.
    pub fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }
}

/// Appends a launch's events to its `events.toml`.
pub struct EventLogger {
    file_path: PathBuf,
}

impl EventLogger {
    /// A logger for `session`, creating its log directory.
    pub fn new(session: &LaunchSession) -> Result<Self> {
        std::fs::create_dir_all(&session.log_dir)?;
        let file_path = session.event_log_path();
        Ok(Self { file_path })
    }

    /// Append an event, with secrets in `metadata` redacted.
    pub fn log(
        &self,
        level: LogLevel,
        event_type: &str,
        message: String,
        stage: Option<String>,
        metadata: HashMap<String, String>,
    ) -> Result<()> {
        let event = LogEvent {
            timestamp: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
            level,
            event_type: event_type.to_string(),
            message,
            stage,
            metadata: super::redact_sensitive(metadata),
        };

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)?;

        // One `[[event]]` table per event: appending keeps the file valid TOML.
        #[derive(Serialize)]
        struct One<'a> {
            event: [&'a LogEvent; 1],
        }
        writeln!(file, "{}", toml::to_string(&One { event: [&event] })?)?;

        Ok(())
    }

    /// Append an `Info` event.
    pub fn info(
        &self,
        event_type: &str,
        message: String,
        stage: Option<String>,
        metadata: HashMap<String, String>,
    ) -> Result<()> {
        self.log(LogLevel::Info, event_type, message, stage, metadata)
    }

    /// Append an `Error` event.
    pub fn error(
        &self,
        event_type: &str,
        message: String,
        stage: Option<String>,
        metadata: HashMap<String, String>,
    ) -> Result<()> {
        self.log(LogLevel::Error, event_type, message, stage, metadata)
    }
}
