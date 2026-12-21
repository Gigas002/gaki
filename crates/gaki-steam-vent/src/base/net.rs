use std::{borrow::Cow, fmt::Display};

/// A unique (per-session) identifier that links request-response pairs
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct JobId(pub(crate) u64);

impl JobId {
    pub fn new(id: u64) -> Self {
        JobId(id)
    }

    pub fn id(&self) -> u64 {
        self.0
    }
}

impl Default for JobId {
    fn default() -> Self {
        JobId::NONE
    }
}

impl Display for JobId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Job({})", self.0)
    }
}

impl JobId {
    pub const NONE: JobId = JobId(u64::MAX);
}

/// A non-validated steam id
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct RawSteamId(pub(crate) u64);

impl RawSteamId {
    pub fn new(id: u64) -> Self {
        RawSteamId(id)
    }

    pub fn id(&self) -> u64 {
        self.0
    }
}

impl Default for RawSteamId {
    fn default() -> Self {
        RawSteamId::NONE
    }
}

impl RawSteamId {
    pub const NONE: RawSteamId = RawSteamId(0);
}

/// The header send with every message
#[derive(Debug, Clone, Default)]
pub struct NetMessageHeader {
    /// The job this message belongs to, on the sender's side.
    pub source_job_id: JobId,
    /// The job this message answers, on the receiver's side.
    pub target_job_id: JobId,
    /// The Steam ID of the session.
    pub steam_id: RawSteamId,
    /// The session's ID.
    pub session_id: i32,
    /// The service method this message calls, if any.
    pub target_job_name: Option<Cow<'static, str>>,
    /// The result code (an [`crate::EResult`]) of a response.
    pub result: Option<i32>,
    /// The app the message is sent for.
    pub source_app_id: Option<u32>,
}
