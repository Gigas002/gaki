//! `SteamClient` methods: lifecycle, connection, auth, login, account.
//!
//! Split out of `steam_client.rs` for readability; the struct, shared imports
//! and free helpers live in the parent module (in scope via `use super::*`).
use super::*;
use crate::auth::store::APP;
use crate::core::error::{ErrorKind, TypedError};
use crate::web::web_session::WebSession;
use gaki_steam_vent_proto::steammessages_auth_steamclient::{
    CAuthentication_AccessToken_GenerateForApp_Request,
    CAuthentication_AccessToken_GenerateForApp_Response,
};
use gaki_steam_vent_proto::steammessages_clientserver_friends::CMsgClientPersonaState;
use tokio_stream::StreamExt;

impl SteamClient {
    /// A client that is not connected yet.
    pub fn new() -> Result<Self> {
        Ok(Self {
            connection: None,
            connector: Connector::new(APP),
            offline: false,
            pending_confirmations: Vec::new(),
            restore_error: None,
        })
    }

    /// Build a client that **reuses an already-authenticated [`Connection`]** — no
    /// CM connect, no logon. This is how the daemon serves commands: it holds one
    /// live session and hands each request a cheap clone-backed client over the same
    /// connection (steam-vent multiplexes jobs and keeps the session alive), so the
    /// per-invocation re-logon that triggers Steam's rate limits never happens.
    pub fn from_shared(connection: Connection) -> Self {
        Self {
            connection: Some(connection),
            connector: Connector::new(APP),
            offline: false,
            pending_confirmations: Vec::new(),
            restore_error: None,
        }
    }

    /// Whether a signed-in connection is up.
    pub fn is_authenticated(&self) -> bool {
        self.connection.is_some()
    }

    /// Remember why a restore failed, for typed reporting.
    pub fn set_restore_error(&mut self, err: anyhow::Error) {
        self.restore_error = Some(Arc::new(err));
    }

    /// Why restoring the stored session failed, if it did.
    pub fn restore_error(&self) -> Option<&anyhow::Error> {
        self.restore_error.as_deref()
    }

    /// Whether the client is offline, working from the cached library.
    pub fn is_offline(&self) -> bool {
        self.offline
    }

    /// The signed-in connection, if there is one.
    pub fn connection(&self) -> Option<&Connection> {
        self.connection.as_ref()
    }

    /// Lightweight round-trip that confirms the shared connection is *actually* alive: a
    /// dropped session is invisible until a real request fails. The daemon's liveness loop
    /// calls this to notice one early.
    pub async fn probe_alive(&self) -> Result<()> {
        Ok(gaki_steam_session::probe(self.require_connection()?).await?)
    }

    /// Build a Steam Cloud client over the current connection (for save sync).
    #[cfg(feature = "cloud")]
    pub fn cloud_client(&self) -> Result<crate::library::cloud_sync::CloudClient> {
        let connection = self.require_connection_owned()?;
        Ok(crate::library::cloud_sync::CloudClient::new(connection))
    }

    /// SteamID64 of the logged-in account, if connected.
    pub fn steam_id(&self) -> Option<u64> {
        self.connection
            .as_ref()
            .map(|connection| u64::from(connection.steam_id()))
    }

    /// Sign out and delete the stored session.
    pub async fn logout(&mut self) -> Result<()> {
        self.connection = None;
        self.offline = false;
        delete_session().await?;
        Ok(())
    }

    /// Revoke `refresh_token` at Steam for good (`Authentication.RevokeToken`,
    /// permanent), so a copy of it stops working too. Needs a live connection.
    pub async fn revoke_refresh_token(&self, refresh_token: &secrecy::SecretString) -> Result<()> {
        gaki_steam_session::revoke(self.require_connection()?, refresh_token)
            .await
            .context("Steam refused to revoke the refresh token")
    }

    /// The account's encrypted app ticket for `appid`, as DRM checks want it.
    pub async fn get_app_ticket(&self, appid: u32) -> Result<Vec<u8>> {
        let connection = self.require_connection()?;

        let mut request = CMsgClientGetAppOwnershipTicket::new();
        request.set_app_id(appid);

        let response: gaki_steam_vent_proto::steammessages_clientserver::CMsgClientGetAppOwnershipTicketResponse =
            connection
                .job(request)
                .await
                .context("failed requesting app ownership ticket")?;

        let ticket = response.ticket().to_vec();
        if ticket.is_empty() {
            bail!("Steam returned an empty app ownership ticket for app {appid}");
        }
        Ok(ticket)
    }

    /// Request an encrypted app ticket.
    pub async fn request_encrypted_app_ticket(&self, appid: u32) -> Result<EncryptedTicketOutcome> {
        let connection = self.require_connection()?;

        let mut request = CMsgClientRequestEncryptedAppTicket::new();
        request.set_app_id(appid);

        let response: gaki_steam_vent_proto::steammessages_clientserver::CMsgClientRequestEncryptedAppTicketResponse =
            connection
                .job(request)
                .await
                .context("failed requesting encrypted app ticket")?;
        extract_encrypted_ticket(&response, appid)
    }

    /// The account's details; empty when not signed in.
    pub async fn get_account_data(&self) -> AccountData {
        let Some(connection) = self.connection.as_ref() else {
            return AccountData::default();
        };

        let mut data = AccountData {
            steam_id: u64::from(connection.steam_id()),
            country: connection.ip_country_code().to_string(),
            ..Default::default()
        };

        // Attempt to populate from persistent session info
        if let Ok(session) = load_session().await
            && let Some(name) = session.account_name
        {
            data.account_name = name;
        }

        if data.account_name.is_empty() {
            data.account_name = "Steam User".to_string();
        }

        data.email = "Hidden".to_string();
        data.email_validated = true;

        data
    }

    /// Fetch the logged-in account's own persona (display) name directly over the
    /// CM connection — no web request. Subscribes to persona state, announces the
    /// configured presence so Steam delivers persona data, requests our own
    /// SteamID's state, and reads `player_name` from the reply. Best-effort:
    /// returns `None` if the connection isn't up or Steam doesn't answer in time.
    ///
    /// Steam withholds persona state from a refresh-token ("offline") logon until a
    /// persona is announced *with* `need_persona_response` (the mechanism
    /// `collect_friends` relies on); that response includes our own persona (Steam
    /// sends self first) alongside the friends burst, which we scan for our own ID.
    pub async fn own_persona_name(&self) -> Option<String> {
        let connection = self.connection.as_ref()?;
        let own_id = u64::from(connection.steam_id());
        // Subscribe before announcing/requesting so the reply can't be missed.
        let mut persona_stream = connection.on::<CMsgClientPersonaState>();

        if let Err(e) = self.announce_configured_presence().await {
            tracing::debug!("own_persona_name: announce failed: {e}");
        }
        if let Err(e) = self.request_friend_data(&[own_id]).await {
            tracing::debug!("own_persona_name: request failed: {e}");
        }

        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(6);
        let mut seen = 0usize;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                tracing::debug!("own_persona_name: timed out after {seen} persona message(s)");
                return None;
            }
            match tokio::time::timeout(remaining, persona_stream.next()).await {
                Ok(Some(Ok(state))) => {
                    seen += 1;
                    for fr in &state.friends {
                        if fr.friendid() == own_id && !fr.player_name().is_empty() {
                            return Some(fr.player_name().to_string());
                        }
                    }
                }
                Ok(Some(Err(_))) => continue, // lagged — keep waiting
                _ => {
                    tracing::debug!("own_persona_name: stream ended after {seen} message(s)");
                    return None;
                }
            }
        }
    }

    /// What Steam Guard asked for in the last sign-in attempt.
    pub fn pending_confirmations(&self) -> &[ConfirmationPrompt] {
        &self.pending_confirmations
    }

    /// Find Steam's servers, or go offline when there are none and a library is cached.
    pub async fn connect(&mut self) -> Result<()> {
        match self.connector.servers().await {
            Ok(_) => {
                self.offline = false;
                Ok(())
            }
            Err(err) => {
                if self.try_enter_offline_mode().await? {
                    tracing::warn!("Steam unavailable; entering offline mode");
                    return Ok(());
                }
                Err(err.into())
            }
        }
    }

    pub(crate) async fn try_enter_offline_mode(&mut self) -> Result<bool> {
        let cache_path = library_cache_path()?;
        if cache_path.exists() {
            self.offline = true;
            self.connection = None;
            return Ok(true);
        }
        Ok(false)
    }

    /// Sign in again with the stored session.
    pub async fn restore_session(&mut self) -> Result<SessionState> {
        let stored = load_session().await?;
        let signed_in = match self.connector.resume_with(stored).await {
            Err(gaki_steam_session::Error::NoServers(_))
                if self.try_enter_offline_mode().await? =>
            {
                tracing::warn!("Steam unavailable; entering offline mode");
                return Err(offline_error("offline mode: using cached library"));
            }
            other => other?,
        };
        self.accept(signed_in).await
    }

    /// Log in with account credentials.
    ///
    /// * `guard_code` — a Steam Guard code supplied up front (non-interactive).
    /// * `interactive_pin` — when `true` and no `guard_code` is given, Steam Guard
    ///   codes are read **interactively from stdin** (the `login --pin` flow). The
    ///   prompt appears only once Steam has begun the auth session, so email codes
    ///   (which Steam sends at that point) work correctly.
    pub async fn login(
        &mut self,
        account_name: String,
        password: String,
        guard_code: Option<String>,
        interactive_pin: bool,
    ) -> Result<SessionState> {
        self.connect().await?;
        if self.is_offline() {
            return Err(offline_error("offline mode: using cached library"));
        }
        let guard = match guard_code.filter(|code| !code.trim().is_empty()) {
            Some(code) => GuardInput::Code(code),
            None if interactive_pin => GuardInput::Terminal,
            None => GuardInput::Approval,
        };
        let machine_tokens = guard_data_path(&crate::core::config::cache_dir()?);
        let result = self
            .connector
            .login(account_name, &password.into(), guard, &machine_tokens)
            .await;
        if let Err(gaki_steam_session::Error::GuardRequired(prompts)) = &result {
            self.pending_confirmations.clone_from(prompts);
        }
        self.accept(result?).await
    }

    /// Log in by having the user scan a QR code with the Steam Mobile app.
    ///
    /// `on_event` receives [`QrEvent::Challenge`] with the URL to display — initially
    /// and again whenever Steam rotates or regenerates the code — plus a one-shot
    /// [`QrEvent::Scanned`] once the user scans the code, so the caller can swap the
    /// QR for a "waiting for approval" spinner.
    pub async fn login_qr<F>(&mut self, timeout: Duration, on_event: F) -> Result<SessionState>
    where
        F: FnMut(QrEvent),
    {
        self.connect().await?;
        if self.is_offline() {
            return Err(offline_error("offline mode: cannot start QR login"));
        }
        let signed_in = self.connector.login_qr(timeout, on_event).await?;
        self.accept(signed_in).await
    }

    /// Use a new connection from now on, and store its session.
    async fn accept(&mut self, signed_in: SignedIn) -> Result<SessionState> {
        self.connection = Some(signed_in.connection);
        self.offline = false;
        self.pending_confirmations.clear();
        save_session(&signed_in.session).await?;
        Ok(signed_in.session)
    }
}

/// Steam unreachable; cached data only.
fn offline_error(message: &str) -> anyhow::Error {
    anyhow!(TypedError::new(ErrorKind::Offline, message))
}

/// Whole serialized envelope; consumers need it.
pub(crate) fn extract_encrypted_ticket(
    response: &gaki_steam_vent_proto::steammessages_clientserver::CMsgClientRequestEncryptedAppTicketResponse,
    appid: u32,
) -> Result<EncryptedTicketOutcome> {
    let eresult = response.eresult();
    if eresult != 1 {
        return Ok(EncryptedTicketOutcome::Refused(eresult));
    }
    let envelope = response
        .encrypted_app_ticket
        .as_ref()
        .context("encrypted ticket response carried no ticket")?;
    if envelope.encrypted_ticket().is_empty() {
        bail!("Steam returned an empty encrypted app ticket for app {appid}");
    }
    let bytes = envelope
        .write_to_bytes()
        .context("failed serializing encrypted app ticket")?;
    Ok(EncryptedTicketOutcome::Issued(bytes))
}

impl SteamClient {
    /// Mint a Steam web session from the current CM session.
    ///
    /// Exchanges the session's refresh token (held by the live connection) for a fresh, web-scoped access token via
    /// `Authentication.GenerateAccessTokenForApp`, then builds the cookie set. This
    /// reuses the one shared connection — no extra logon.
    pub async fn web_session(&self) -> Result<WebSession> {
        let connection = self.require_connection()?;
        let steam_id = u64::from(connection.steam_id());
        let refresh_token = connection.refresh_token().token().to_string();
        if refresh_token.is_empty() {
            bail!("no Steam token available for a web session; run `gaki-cli login`");
        }

        let mut req = CAuthentication_AccessToken_GenerateForApp_Request::new();
        req.set_refresh_token(refresh_token);
        req.set_steamid(steam_id);

        let resp: CAuthentication_AccessToken_GenerateForApp_Response = connection
            .service_method(req)
            .await
            .map_err(|e| anyhow!("failed to mint a web access token: {e}"))?;
        let token = resp.access_token();
        if token.is_empty() {
            bail!("Steam returned an empty web access token");
        }
        let country = Some(connection.ip_country_code()).filter(|c| !c.is_empty());
        WebSession::new(steam_id, token, country)
    }
}
