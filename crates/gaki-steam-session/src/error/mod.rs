use crate::login::ConfirmationPrompt;
use gaki_steam_vent::auth::RefreshTokenError;
use gaki_steam_vent::{ConnectionError, NetworkError, ServerDiscoveryError};
use std::path::PathBuf;
use std::time::Duration;

/// Why a session couldn't be made, stored or restored.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The account file can't be read.
    #[error("failed reading {}", path.display())]
    Read {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// The account file isn't what this crate writes.
    #[error("failed parsing {}", path.display())]
    Parse {
        /// The file.
        path: PathBuf,
        /// Why.
        source: toml::de::Error,
    },
    /// The account file can't be written.
    #[error("could not write {}", path.display())]
    Write {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// The account can't be expressed as TOML.
    #[error("failed serializing the account")]
    Serialize(#[from] toml::ser::Error),
    /// The account file can't be removed.
    #[error("could not remove {}", path.display())]
    Remove {
        /// The file.
        path: PathBuf,
        /// Why.
        source: std::io::Error,
    },
    /// The account file says a secret is stored, but the store hasn't got it.
    #[error("the stored {secret} is missing from {place}; run `{login}` again")]
    SecretMissing {
        /// Which secret: `refresh-token` or `web-token`.
        secret: String,
        /// Where it should be.
        place: &'static str,
        /// The command that signs in.
        login: &'static str,
    },
    /// Secrets are stored per account, and this one names none.
    #[error("a token without a SteamID can't be stored")]
    TokenWithoutSteamId,
    /// There is no usable Secret Service.
    #[error("the OS keyring is unavailable ({reason}); {hint}")]
    Keyring {
        /// What the keyring said.
        reason: String,
        /// What to do about it.
        hint: &'static str,
    },
    /// The task that talks to the secret store died.
    #[error("the secret store task failed")]
    StoreTask(#[source] tokio::task::JoinError),
    /// No session is stored, or one without a refresh token.
    #[error("no persisted {missing} found; run `{login}`")]
    NotSignedIn {
        /// What is missing: `account_name` or `refresh_token`.
        missing: &'static str,
        /// The command that signs in.
        login: &'static str,
    },
    /// The stored refresh token isn't one.
    #[error("the saved Steam session is not a valid refresh token; run `{login}`")]
    BadToken {
        /// The command that signs in.
        login: &'static str,
        /// What is wrong with it.
        source: RefreshTokenError,
    },
    /// Neither Steam's directory nor the built-in list gave a server.
    #[error("failed to discover Steam CM servers and no fallback endpoints were available")]
    NoServers(#[source] ServerDiscoveryError),
    /// Signing in with the stored token failed.
    #[error("refresh token login failed")]
    Resume(#[source] ConnectionError),
    /// No server answered in time.
    #[error("refresh token login failed: Steam CM connection timed out after {}s", .0.as_secs())]
    ConnectTimeout(Duration),
    /// Signing in with a password failed.
    #[error("steam-vent login flow failed")]
    Login(#[source] ConnectionError),
    /// Steam Guard wants something first; ask for it and sign in again.
    #[error("Steam Guard confirmation required")]
    GuardRequired(Vec<ConfirmationPrompt>),
    /// A connection to sign in over couldn't be opened.
    #[error("failed to open anonymous Steam connection for QR login")]
    Anonymous(#[source] ConnectionError),
    /// A request to Steam failed.
    #[error("{method} failed")]
    Request {
        /// The service method.
        method: &'static str,
        /// Why.
        source: NetworkError,
    },
    /// Steam didn't answer the liveness probe in time.
    #[error("liveness probe timed out")]
    ProbeTimeout,
    /// The QR code was scanned, but not approved in time.
    #[error("QR code was scanned but not approved before it expired")]
    QrExpired,
    /// The QR sign-in was declined.
    #[error("QR sign-in was declined or cancelled by Steam")]
    QrDeclined,
    /// The caller's time limit ran out.
    #[error("QR login timed out after {}s without approval", .0.as_secs())]
    QrTimeout(Duration),
}
