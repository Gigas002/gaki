//! Connections to Steam's network: finding a server, signing in with the stored token,
//! checking that a connection is alive.

use crate::{AccountStore, App, Error, SessionState};
use gaki_steam_vent::auth::RefreshToken;
use gaki_steam_vent::{
    Connection, ConnectionError, ConnectionTrait, LoginError, ServerDiscoveryError, ServerList,
};
use gaki_steam_vent_proto::steammessages_auth_steamclient::{
    CAuthentication_Token_Revoke_Request, EAuthTokenRevokeAction,
};
use gaki_steam_vent_proto::steammessages_familygroups_steamclient::{
    CFamilyGroups_GetFamilyGroupForUser_Request, CFamilyGroups_GetFamilyGroupForUser_Response,
};
use secrecy::{ExposeSecret, SecretString};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

mod servers;

/// How long to wait for a single server before giving up on it. The WebSocket handshake
/// has no timeout of its own, so an unresponsive server would otherwise block forever.
pub(crate) const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// How many servers to try before failing. `ServerList` rotates round-robin, so each
/// attempt hits a different one.
const CONNECT_ATTEMPTS: usize = 3;

/// Upper bound on one [`probe`]. Generous enough not to fail when the connection is merely
/// busy (a heavy download), short enough to notice a dead socket soon.
const PROBE_TIMEOUT: Duration = Duration::from_secs(20);

/// A connection that is signed in, and the session it was made with.
#[derive(Clone)]
pub struct SignedIn {
    /// The connection.
    pub connection: Connection,
    /// The account and its tokens.
    pub session: SessionState,
}

/// Opens connections to Steam for one program. Clones share the server list.
#[derive(Clone)]
pub struct Connector {
    pub(crate) app: App,
    servers: Arc<Mutex<Option<ServerList>>>,
}

impl Connector {
    /// Connects as `app`.
    pub fn new(app: App) -> Self {
        Self {
            app,
            servers: Arc::default(),
        }
    }

    /// Steam's servers: from its directory, else the built-in list. Found once.
    pub async fn servers(&self) -> Result<ServerList, Error> {
        let mut known = self.servers.lock().await;
        if let Some(list) = &*known {
            return Ok(list.clone());
        }
        tracing::debug!("discovering Steam CM servers");
        let list = match ServerList::discover().await {
            Ok(list) => list,
            Err(e) => {
                tracing::debug!("CM discovery failed ({e}); using bootstrap endpoints");
                bootstrap_servers().await.map_err(Error::NoServers)?
            }
        };
        *known = Some(list.clone());
        Ok(list)
    }

    /// Sign in with the token in `store`, and store the renewed session. Also how a dropped
    /// connection is replaced.
    pub async fn resume(&self, store: &AccountStore) -> Result<SignedIn, Error> {
        let signed_in = self.resume_with(store.load().await?).await?;
        store.save(&signed_in.session).await?;
        Ok(signed_in)
    }

    /// Sign in with the token in `stored`. Doesn't store the renewed session.
    pub async fn resume_with(&self, stored: SessionState) -> Result<SignedIn, Error> {
        let missing = |missing| Error::NotSignedIn {
            missing,
            login: self.app.login_command,
        };
        let account_name = stored
            .account_name
            .filter(|name| !name.trim().is_empty())
            .ok_or_else(|| missing("account_name"))?;
        let token = stored
            .refresh_token
            .filter(|token| !token.expose_secret().trim().is_empty())
            .ok_or_else(|| missing("refresh_token"))?;

        let connection = self.sign_in_with(&token).await?;
        let mut session = session_of(&connection, account_name);
        session.persona_name = stored.persona_name;
        Ok(SignedIn {
            connection,
            session,
        })
    }

    /// Sign in with a refresh token, moving on to the next server when one doesn't answer.
    pub async fn sign_in_with(&self, token: &SecretString) -> Result<Connection, Error> {
        let token = RefreshToken::new(token.expose_secret().to_owned()).map_err(|source| {
            Error::BadToken {
                login: self.app.login_command,
                source,
            }
        })?;
        let servers = self.servers().await?;
        let mut last = Error::ConnectTimeout(CONNECT_TIMEOUT);
        for attempt in 1..=CONNECT_ATTEMPTS {
            tracing::debug!(
                attempt,
                attempts = CONNECT_ATTEMPTS,
                "signing in with the token"
            );
            let login =
                Connection::login_with_refresh_token_and_logon_id(&servers, &token, logon_id());
            last = match tokio::time::timeout(CONNECT_TIMEOUT, login).await {
                Ok(Ok(connection)) => return Ok(connection),
                Ok(Err(e)) if is_final(&e) => {
                    tracing::warn!("CM logon rejected: {e}; not retrying");
                    return Err(Error::Resume(e));
                }
                Ok(Err(e)) => {
                    tracing::warn!("CM connect attempt {attempt}/{CONNECT_ATTEMPTS} failed: {e}");
                    Error::Resume(e)
                }
                Err(_) => {
                    tracing::warn!(
                        "CM connect attempt {attempt}/{CONNECT_ATTEMPTS} timed out after {}s",
                        CONNECT_TIMEOUT.as_secs()
                    );
                    Error::ConnectTimeout(CONNECT_TIMEOUT)
                }
            };
        }
        Err(last)
    }
}

/// Whether trying again can't help, and would only deepen a lockout.
fn is_final(error: &ConnectionError) -> bool {
    matches!(
        error,
        ConnectionError::LoginError(
            LoginError::RateLimited
                | LoginError::InvalidCredentials
                | LoginError::UnavailableAccount
                | LoginError::InvalidSteamId,
        )
    )
}

async fn bootstrap_servers() -> Result<ServerList, ServerDiscoveryError> {
    let tcp = servers::endpoints().await;
    let ws = tcp.iter().map(ToString::to_string).collect();
    ServerList::new(tcp, ws)
}

/// The session a new connection was made with.
pub(crate) fn session_of(connection: &Connection, account_name: String) -> SessionState {
    SessionState {
        account_name: Some(account_name),
        steam_id: Some(u64::from(connection.steam_id())),
        refresh_token: Some(connection.refresh_token().token())
            .filter(|token| !token.is_empty())
            .map(Into::into),
        ..SessionState::default()
    }
}

/// The logon ID this process sends with every logon.
///
/// Steam ends an older session when a new logon arrives with the same account and the same
/// ID. A fixed ID (steam-vent sends 0 by default) makes two programs, or two processes of
/// one, kick each other off; a random nonzero ID per process lets them stay online side by
/// side, as several Steam clients can.
pub(crate) fn logon_id() -> u32 {
    static ID: std::sync::OnceLock<u32> = std::sync::OnceLock::new();
    *ID.get_or_init(|| rand::random::<u32>().max(1))
}

/// Check that `connection` is alive with one cheap request. A [`Connection`] stays usable in
/// its API after its socket died, so a dropped session is invisible until a request fails.
pub async fn probe(connection: &Connection) -> Result<(), Error> {
    let mut request = CFamilyGroups_GetFamilyGroupForUser_Request::new();
    request.set_steamid(u64::from(connection.steam_id()));
    let _: CFamilyGroups_GetFamilyGroupForUser_Response =
        tokio::time::timeout(PROBE_TIMEOUT, connection.service_method(request))
            .await
            .map_err(|_| Error::ProbeTimeout)?
            .map_err(|source| Error::Request {
                method: "liveness probe",
                source,
            })?;
    Ok(())
}

/// Revoke `refresh_token` at Steam for good, so a copy of it stops working too.
pub async fn revoke(connection: &Connection, refresh_token: &SecretString) -> Result<(), Error> {
    let mut request = CAuthentication_Token_Revoke_Request::new();
    request.set_token(refresh_token.expose_secret().to_owned());
    request.set_revoke_action(EAuthTokenRevokeAction::k_EAuthTokenRevokePermanent);
    connection
        .service_method(request)
        .await
        .map_err(|source| Error::Request {
            method: "Authentication.RevokeToken",
            source,
        })?;
    Ok(())
}

/// Whether an error's text (with its causes) says the connection was dropped, rather than
/// that Steam refused something. Steam drops idle connections, and ones a big download
/// monopolises; [`Connector::resume`] and one more try answer that.
pub fn is_closed_connection(message: &str) -> bool {
    let message = message.to_ascii_lowercase();
    [
        "closed connection",
        "connection closed",
        "connection reset",
        "broken pipe",
    ]
    .iter()
    .any(|text| message.contains(text))
}

#[cfg(test)]
mod tests;
