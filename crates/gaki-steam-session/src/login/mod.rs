//! Signing in for the first time: with a password, or by scanning a QR code.

use crate::connect::{CONNECT_TIMEOUT, logon_id, session_of};
use crate::{Connector, Error, SessionState, SignedIn};
use gaki_steam_vent::auth::{
    AuthConfirmationHandler, ClientInfo, ConfirmationMethod, DeviceConfirmationHandler,
    FileGuardDataStore, UserProvidedAuthConfirmationHandler,
};
use gaki_steam_vent::{Connection, ConnectionError, ConnectionTrait, EResult, NetworkError};
use gaki_steam_vent_proto::steammessages_auth_steamclient::{
    CAuthentication_BeginAuthSessionViaQR_Request, CAuthentication_BeginAuthSessionViaQR_Response,
    CAuthentication_PollAuthSessionStatus_Request, CAuthentication_PollAuthSessionStatus_Response,
    EAuthTokenPlatformType,
};
use secrecy::{ExposeSecret, SecretString};
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::io::{AsyncWriteExt, duplex, sink};

/// What Steam Guard asks for to finish signing in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SteamGuardReq {
    /// A code sent by email.
    EmailCode {
        /// The address's domain, as a hint where to look.
        domain_hint: String,
    },
    /// A code from the Steam Mobile authenticator.
    DeviceCode,
    /// Approval in the Steam Mobile app.
    DeviceConfirmation,
}

/// One way Steam Guard offers to finish a sign-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfirmationPrompt {
    /// What it asks for.
    pub requirement: SteamGuardReq,
    /// Steam's details, like the email address's domain.
    pub details: String,
}

impl From<&ConfirmationMethod> for ConfirmationPrompt {
    fn from(method: &ConfirmationMethod) -> Self {
        prompt(method.confirmation_type(), method.confirmation_details())
    }
}

fn prompt(kind: &str, details: &str) -> ConfirmationPrompt {
    ConfirmationPrompt {
        requirement: match kind {
            "email" => SteamGuardReq::EmailCode {
                domain_hint: details.to_owned(),
            },
            "device code" => SteamGuardReq::DeviceCode,
            _ => SteamGuardReq::DeviceConfirmation,
        },
        details: details.to_owned(),
    }
}

/// A progress event from the QR login flow, handed to the caller's callback.
#[derive(Debug, Clone, Copy)]
pub enum QrEvent<'a> {
    /// A challenge URL to render as a QR code: emitted initially and again each
    /// time Steam rotates or regenerates the code.
    Challenge(&'a str),
    /// The code was scanned in the Steam Mobile app; Steam is now awaiting the
    /// user's approval. Emitted once per session.
    Scanned,
}

/// Where a password sign-in gets a Steam Guard code from, if one is needed.
#[derive(Debug, Clone, Default)]
pub enum GuardInput {
    /// Nowhere: wait for an approval in the Steam Mobile app, and return
    /// [`Error::GuardRequired`] when the account needs a code instead.
    #[default]
    Approval,
    /// This code, which the user already gave.
    Code(String),
    /// Ask on the terminal (stdin, stderr) once Steam wants one, so a code Steam sends by
    /// email then is the right one.
    Terminal,
}

impl Connector {
    /// Sign in with an account name and password. Doesn't store the session.
    ///
    /// Steam Guard's machine tokens are kept in the file `machine_tokens`, so an account
    /// asks for a code only once per device.
    pub async fn login(
        &self,
        account_name: String,
        password: &SecretString,
        guard: GuardInput,
        machine_tokens: &Path,
    ) -> Result<SignedIn, Error> {
        let result = match guard {
            GuardInput::Code(code) if !code.trim().is_empty() => {
                let line = format!("{}\n", code.trim());
                // The buffer holds the whole line, so writing it can't wait for a reader.
                let (mut writer, reader) = duplex(line.len());
                let _ = writer.write_all(line.as_bytes()).await;
                drop(writer);
                let handler = (
                    UserProvidedAuthConfirmationHandler::new(reader, sink()),
                    DeviceConfirmationHandler,
                );
                self.login_with(&account_name, password, handler, machine_tokens)
                    .await?
            }
            GuardInput::Terminal => {
                tracing::info!("waiting for a Steam Guard code: enter it when prompted below");
                let handler = (
                    UserProvidedAuthConfirmationHandler::new(
                        tokio::io::stdin(),
                        tokio::io::stderr(),
                    ),
                    DeviceConfirmationHandler,
                );
                self.login_with(&account_name, password, handler, machine_tokens)
                    .await?
            }
            GuardInput::Approval | GuardInput::Code(_) => {
                self.login_with(
                    &account_name,
                    password,
                    DeviceConfirmationHandler,
                    machine_tokens,
                )
                .await?
            }
        };
        let connection = result.map_err(|error| match error {
            ConnectionError::UnsupportedConfirmationAction(methods) => {
                Error::GuardRequired(methods.iter().map(Into::into).collect())
            }
            other => Error::Login(other),
        })?;
        let session = session_of(&connection, account_name);
        Ok(SignedIn {
            connection,
            session,
        })
    }

    async fn login_with<H: AuthConfirmationHandler>(
        &self,
        account_name: &str,
        password: &SecretString,
        handler: H,
        machine_tokens: &Path,
    ) -> Result<Result<Connection, ConnectionError>, Error> {
        Ok(Connection::login_with_logon_id(
            &self.servers().await?,
            account_name,
            password.expose_secret(),
            FileGuardDataStore::new(machine_tokens.to_path_buf()),
            handler,
            &ClientInfo::new(self.app.name.to_owned()),
            logon_id(),
        )
        .await)
    }

    /// Sign in by having the user scan a QR code with the Steam Mobile app. Doesn't store
    /// the session.
    ///
    /// `on_event` receives the URL to show, again whenever Steam rotates the code or this
    /// renews an expired one, and a notice once the code was scanned.
    pub async fn login_qr(
        &self,
        timeout: Duration,
        mut on_event: impl FnMut(QrEvent),
    ) -> Result<SignedIn, Error> {
        // Neither call needs an account, so they go over an anonymous connection.
        let anonymous = Connection::anonymous(&self.servers().await?)
            .await
            .map_err(Error::Anonymous)?;

        // Steam expires a QR session well before the caller's time limit. As the official
        // client does, begin a new one and show its code, so the code on screen stays
        // scannable for as long as the caller waits.
        let deadline = Instant::now() + timeout;
        let mut shown = String::new();
        let mut scanned = false;
        'session: loop {
            if Instant::now() >= deadline {
                return Err(Error::QrTimeout(timeout));
            }
            let mut begin = CAuthentication_BeginAuthSessionViaQR_Request::new();
            begin.set_device_friendly_name(self.app.name.to_owned());
            begin.set_platform_type(EAuthTokenPlatformType::k_EAuthTokenPlatformType_SteamClient);
            begin.set_website_id("Client".to_owned());
            let begun: CAuthentication_BeginAuthSessionViaQR_Response = anonymous
                .service_method(begin)
                .await
                .map_err(|source| Error::Request {
                    method: "Authentication.BeginAuthSessionViaQR",
                    source,
                })?;
            // Steam suggests an interval; keep to a sane floor.
            let interval = Duration::from_secs_f32(begun.interval().max(2.0));
            if begun.challenge_url() != shown {
                shown = begun.challenge_url().to_owned();
                on_event(QrEvent::Challenge(&shown));
            }

            loop {
                // Never sleep past the deadline.
                let left = deadline.saturating_duration_since(Instant::now());
                tokio::time::sleep(interval.min(left)).await;
                if Instant::now() >= deadline {
                    return Err(Error::QrTimeout(timeout));
                }

                let mut poll = CAuthentication_PollAuthSessionStatus_Request::new();
                poll.set_client_id(begun.client_id());
                poll.set_request_id(begun.request_id().to_vec());
                let answer =
                    tokio::time::timeout(CONNECT_TIMEOUT, anonymous.service_method(poll)).await;
                let status: CAuthentication_PollAuthSessionStatus_Response = match answer {
                    Ok(Ok(status)) => status,
                    Ok(Err(source)) => match poll_step(&source, scanned) {
                        PollStep::Renew => {
                            tracing::info!("QR session ended unscanned; renewing the code");
                            continue 'session;
                        }
                        PollStep::Fail(error) => return Err(error),
                        PollStep::Other => {
                            return Err(Error::Request {
                                method: "Authentication.PollAuthSessionStatus",
                                source,
                            });
                        }
                    },
                    Err(_) => {
                        tracing::warn!("QR status poll timed out; retrying");
                        continue;
                    }
                };

                if status.had_remote_interaction() && !scanned {
                    scanned = true;
                    on_event(QrEvent::Scanned);
                }
                // Steam rotates the code; show it again only when it did change.
                if status.has_new_challenge_url() && status.new_challenge_url() != shown {
                    shown = status.new_challenge_url().to_owned();
                    on_event(QrEvent::Challenge(&shown));
                }
                if !status.refresh_token().is_empty() {
                    let token = SecretString::from(status.refresh_token());
                    let connection = self.sign_in_with(&token).await?;
                    let session = SessionState {
                        refresh_token: Some(token),
                        ..session_of(&connection, status.account_name().to_owned())
                    };
                    return Ok(SignedIn {
                        connection,
                        session,
                    });
                }
            }
        }
    }
}

/// What a failed poll of a QR session means.
#[derive(Debug)]
enum PollStep {
    /// Begin another session, with a new code.
    Renew,
    /// The sign-in is over.
    Fail(Error),
    /// Nothing about the sign-in: the request itself failed.
    Other,
}

fn poll_step(error: &NetworkError, scanned: bool) -> PollStep {
    let NetworkError::ApiError(result) = error else {
        return PollStep::Other;
    };
    match result {
        EResult::Expired if scanned => PollStep::Fail(Error::QrExpired),
        // Declining in the app looks like this.
        EResult::FileNotFound | EResult::Cancelled if scanned => PollStep::Fail(Error::QrDeclined),
        EResult::Expired | EResult::FileNotFound | EResult::Cancelled => PollStep::Renew,
        _ => PollStep::Other,
    }
}

#[cfg(test)]
mod tests;
