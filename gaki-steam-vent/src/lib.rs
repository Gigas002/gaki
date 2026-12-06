// Based on aurelia-steam-vent (MIT); see README.md and LICENSE-MIT.
//! A client for Steam's CM network: server discovery, login, the encrypted
//! session, and typed RPC/notification messaging over it.
//!
//! Fork of [aurelia-steam-vent] (itself a fork of [steam-vent] with
//! per-session logon IDs). `aurelia-steam-vent-core` lives on as the internal
//! `base` module and `aurelia-steam-vent-chat` as the `chat` module behind the
//! `chat` feature; README.md lists what else changed.
//!
//! [aurelia-steam-vent]: https://codeberg.org/Drackrath/aurelia-steam-vent
//! [steam-vent]: https://codeberg.org/steam-vent/steam-vent

/// Signing in: credentials, QR codes, Steam Guard confirmations and refresh tokens.
pub mod auth;
mod base;
#[cfg(feature = "chat")]
pub mod chat;
/// The connection to a Steam CM server, signed in or anonymous.
pub mod connection;
mod eresult;
/// Messages received from Steam, decoded by kind.
pub mod message;
mod net;
mod serverlist;
mod session;
mod transport;

#[cfg(test)]
mod test_support;

/// Make ring the process's TLS crypto provider. Every HTTPS client and the
/// CM websocket need one, so call this before building either; calling it
/// again does nothing.
pub fn install_crypto_provider() {
    // Fails only when a provider is already installed, which is the goal.
    // rustls 0.23.48 deprecates ring's provider (no post-quantum key
    // exchange); gaki keeps it (docs/DECISIONS.md, 2026-12-06).
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
}

pub use base::{
    ConnectionTrait, NetMessageHeader, ReadonlyConnection, ReceivableMessage, SendableMessage,
    ServiceMethodRequest,
};
pub use connection::Connection;
pub use eresult::EResult;
pub use net::{NetworkError, RawNetMessage};
pub use serverlist::{DiscoverOptions, ServerDiscoveryError, ServerList};
pub use session::{ConnectionError, LoginError};
