//! Typed error kinds, and the exit codes they map to.

use std::fmt;
use std::time::Duration;

#[cfg(feature = "authentication")]
use gaki_steam_vent::{EResult, LoginError, NetworkError};

/// What kind of failure an error is; [`ErrorKind::exit_code`] maps it to the
/// process's exit code. The install backlog stores it by its snake_case name
/// (`error_type` in `install_backlog.toml`), so names must not change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorKind {
    /// The input is wrong.
    InvalidInput,
    /// What was asked for doesn't exist.
    NotFound,
    /// Steam asks to wait before trying again.
    RateLimited,
    /// The account may not do this.
    AccessDenied,
    /// The other user's privacy settings hide it.
    PrivacyRestricted,
    /// The network didn't answer in time.
    NetworkTimeout,
    /// A web page or API answered in a shape gaki doesn't know.
    SourceChanged,
    /// A sign-in is needed.
    AuthRequired,
    /// Sign-in declined or dropped by Steam.
    LoginDenied,
    /// Scanned code expired before approval.
    LoginExpired,
    /// Caller's time limit reached.
    Timeout,
    /// Stopped on request (`install stop`, pause).
    Cancelled,
    /// No space or quota left.
    DiskFull,
    /// No network route or DNS.
    Offline,
    /// Anything else.
    Unknown,
}

impl ErrorKind {
    /// Exit code; sysexits for scriptable kinds.
    pub fn exit_code(self) -> i32 {
        match self {
            Self::RateLimited => 75,
            Self::AuthRequired => 77,
            Self::LoginDenied => 80,
            Self::LoginExpired => 81,
            Self::Timeout => 82,
            Self::Cancelled => 83,
            Self::DiskFull => 85,
            Self::Offline => 86,
            _ => 1,
        }
    }
}

/// Error with a kind known at source.
#[derive(Debug)]
pub struct TypedError {
    /// The kind.
    pub kind: ErrorKind,
    /// What went wrong.
    pub message: String,
    /// How long to wait before trying again, when Steam says.
    pub retry_after: Option<Duration>,
}

impl TypedError {
    /// An error of `kind` described by `message`.
    pub fn new(kind: ErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
            retry_after: None,
        }
    }

    /// Set how long to wait before trying again.
    pub fn with_retry_after(mut self, retry_after: Option<Duration>) -> Self {
        self.retry_after = retry_after;
        self
    }
}

impl fmt::Display for TypedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)?;
        if let Some(d) = self.retry_after {
            write!(f, " (retry after {}s)", d.as_secs())?;
        }
        Ok(())
    }
}

impl std::error::Error for TypedError {}

/// Outcome of classifying an error chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classified {
    /// The kind.
    pub kind: ErrorKind,
    /// How long to wait before trying again, when known.
    pub retry_after: Option<Duration>,
}

/// Walk the cause chain, outermost first.
pub fn classify(err: &anyhow::Error) -> Classified {
    for cause in err.chain() {
        if let Some(t) = cause.downcast_ref::<TypedError>() {
            return Classified {
                kind: t.kind,
                retry_after: t.retry_after,
            };
        }
        #[cfg(feature = "authentication")]
        if let Some(s) = cause.downcast_ref::<gaki_steam_session::Error>()
            && let Some(kind) = session_kind(s)
        {
            return Classified {
                kind,
                retry_after: None,
            };
        }
        #[cfg(feature = "authentication")]
        if let Some(n) = cause.downcast_ref::<NetworkError>()
            && let Some(kind) = network_kind(n)
        {
            return Classified {
                kind,
                retry_after: None,
            };
        }
        #[cfg(feature = "authentication")]
        if let Some(l) = cause.downcast_ref::<LoginError>()
            && let Some(kind) = login_kind(l)
        {
            return Classified {
                kind,
                retry_after: None,
            };
        }
        #[cfg(feature = "authentication")]
        if let Some(r) = cause.downcast_ref::<reqwest::Error>()
            && (r.is_timeout() || r.is_connect())
        {
            return Classified {
                kind: reqwest_kind(r),
                retry_after: None,
            };
        }
        if let Some(kind) = cause.downcast_ref::<std::io::Error>().and_then(io_kind) {
            return Classified {
                kind,
                retry_after: None,
            };
        }
    }
    // Text-only errors (e.g. CDN strings).
    Classified {
        kind: message_kind(&format!("{err:#}")).unwrap_or(ErrorKind::Unknown),
        retry_after: None,
    }
}

/// Kind for an OS I/O error.
pub fn io_kind(err: &std::io::Error) -> Option<ErrorKind> {
    use std::io::ErrorKind as Io;
    Some(match err.kind() {
        Io::StorageFull | Io::QuotaExceeded => ErrorKind::DiskFull,
        Io::NetworkUnreachable | Io::HostUnreachable | Io::NetworkDown => ErrorKind::Offline,
        Io::TimedOut | Io::ConnectionRefused => ErrorKind::NetworkTimeout,
        _ => return None,
    })
}

/// Offline when DNS or routing failed.
#[cfg(feature = "authentication")]
fn reqwest_kind(err: &reqwest::Error) -> ErrorKind {
    let mut source = std::error::Error::source(err);
    while let Some(cause) = source {
        let kind = cause
            .downcast_ref::<std::io::Error>()
            .and_then(io_kind)
            .or_else(|| message_kind(&cause.to_string()));
        if kind == Some(ErrorKind::Offline) {
            return ErrorKind::Offline;
        }
        source = cause.source();
    }
    ErrorKind::NetworkTimeout
}

/// OS messages for disk-full and offline.
const MESSAGE_KINDS: &[(&str, ErrorKind)] = &[
    ("no space left on device", ErrorKind::DiskFull),
    ("disk quota exceeded", ErrorKind::DiskFull),
    // Windows ERROR_DISK_FULL, also via Wine.
    ("not enough space on the disk", ErrorKind::DiskFull),
    ("dns error", ErrorKind::Offline),
    ("failed to lookup address", ErrorKind::Offline),
    ("name or service not known", ErrorKind::Offline),
    ("temporary failure in name resolution", ErrorKind::Offline),
    ("no such host is known", ErrorKind::Offline),
    ("network is unreachable", ErrorKind::Offline),
    ("network is down", ErrorKind::Offline),
    ("no route to host", ErrorKind::Offline),
];

/// Kind from an error's text.
pub fn message_kind(text: &str) -> Option<ErrorKind> {
    let text = text.to_ascii_lowercase();
    MESSAGE_KINDS
        .iter()
        .find(|(needle, _)| text.contains(needle))
        .map(|(_, kind)| *kind)
}

/// Kind for a Steam `EResult`, if any.
#[cfg(feature = "authentication")]
pub fn eresult_kind(result: EResult) -> Option<ErrorKind> {
    Some(match result {
        EResult::RateLimitExceeded
        | EResult::LimitExceeded
        | EResult::AccountLimitExceeded
        | EResult::AccountActivityLimitExceeded => ErrorKind::RateLimited,
        EResult::AccessDenied => ErrorKind::AccessDenied,
        EResult::FileNotFound => ErrorKind::NotFound,
        EResult::NoConnection
        | EResult::Busy
        | EResult::ServiceUnavailable
        | EResult::TryAnotherCM => ErrorKind::NetworkTimeout,
        _ => return None,
    })
}

/// Kind of a session error that isn't told by its cause.
#[cfg(feature = "authentication")]
fn session_kind(err: &gaki_steam_session::Error) -> Option<ErrorKind> {
    use gaki_steam_session::Error;
    match err {
        Error::QrExpired => Some(ErrorKind::LoginExpired),
        Error::QrDeclined => Some(ErrorKind::LoginDenied),
        Error::QrTimeout(_) => Some(ErrorKind::Timeout),
        _ => None,
    }
}

#[cfg(feature = "authentication")]
fn network_kind(err: &NetworkError) -> Option<ErrorKind> {
    match err {
        NetworkError::ApiError(result) => eresult_kind(*result),
        NetworkError::Timeout | NetworkError::EOF => Some(ErrorKind::NetworkTimeout),
        _ => None,
    }
}

#[cfg(feature = "authentication")]
fn login_kind(err: &LoginError) -> Option<ErrorKind> {
    match err {
        LoginError::RateLimited => Some(ErrorKind::RateLimited),
        LoginError::InvalidCredentials
        | LoginError::SteamGuardRequired
        | LoginError::UnavailableAccount => Some(ErrorKind::AuthRequired),
        LoginError::Unknown(result) => eresult_kind(*result),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
