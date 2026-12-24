//! Steam sessions for any program that talks to Steam's network: signing in (password or
//! QR code), keeping the tokens in the OS keyring, resuming and reconnecting.
//!
//! Nothing here knows which program uses it: an [`App`] says what it is called, and the
//! caller says where its files go.
//!
//! ```no_run
//! # async fn example() -> Result<(), gaki_steam_session::Error> {
//! use gaki_steam_session::{AccountStore, App, Connector, Keyring};
//! use std::sync::Arc;
//!
//! const APP: App = App {
//!     name: "example",
//!     login_command: "example login",
//!     keyring_hint: "start a Secret Service keyring",
//! };
//! let store = AccountStore::new(APP, "/state/account.toml", Arc::new(Keyring::new(APP)));
//! let connector = Connector::new(APP);
//! let connection = connector.resume(&store).await?.connection;
//! # Ok(())
//! # }
//! ```

mod account;
mod connect;
mod error;
mod login;
mod secrets;

pub use account::{AccountStore, SessionState, StoredAccount};
pub use connect::{Connector, SignedIn, is_closed_connection, probe, revoke};
pub use error::Error;
pub use login::{ConfirmationPrompt, GuardInput, QrEvent, SteamGuardReq};
pub use secrets::{Keyring, Memory, SecretStore, refresh_token_key, web_token_key};

/// The program a session belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct App {
    /// Its name: the keyring service its secrets are stored under, and the device name Steam
    /// shows in the account's list of authorized devices.
    pub name: &'static str,
    /// The command that signs in, for messages that ask for it.
    pub login_command: &'static str,
    /// What to do without a keyring, as the end of an error message.
    pub keyring_hint: &'static str,
}

#[cfg(test)]
pub(crate) const TEST_APP: App = App {
    name: "test-app",
    login_command: "test-app login",
    keyring_hint: "start one",
};
