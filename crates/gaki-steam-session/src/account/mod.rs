//! The stored account: a TOML file saying who is signed in, and the tokens in a
//! [`SecretStore`]. No token is ever written to the file.

use crate::secrets::{SecretStore, refresh_token_key, web_token_key};
use crate::{App, Error};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The signed-in account and its tokens. The tokens are [`SecretString`]s:
/// redacted in `Debug`, zeroed when dropped, and never serialized (they are
/// stored only through a [`SecretStore`]).
#[derive(Debug, Clone, Default)]
pub struct SessionState {
    /// The account name.
    pub account_name: Option<String>,
    /// Public display (persona) name, for messages.
    pub persona_name: Option<String>,
    /// The account's Steam ID.
    pub steam_id: Option<u64>,
    /// The token that renews the session without the password.
    pub refresh_token: Option<SecretString>,
    /// The client instance this session was made from.
    pub client_instance_id: Option<u64>,
    /// Web-scoped access token pasted from the browser. Enables Steam's web pages without
    /// a network session; short-lived (expiry is inside the JWT). Not a refresh token.
    pub web_token: Option<SecretString>,
}

/// Who is signed in, and which secrets the store holds for them. Nothing in it is secret.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AccountFile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    account_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    persona_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    steam_id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    client_instance_id: Option<u64>,
    /// A refresh token is in the secret store.
    #[serde(default)]
    refresh_token: bool,
    /// A browser web token is in the secret store.
    #[serde(default)]
    web_token: bool,
}

impl AccountFile {
    fn name(&self) -> Option<&str> {
        [&self.persona_name, &self.account_name]
            .into_iter()
            .flatten()
            .map(|name| name.trim())
            .find(|name| !name.is_empty())
    }
}

/// The stored session, as seen from the account file alone (no secret store).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoredAccount {
    /// None stored.
    None,
    /// One is stored; its account is unknown.
    Unknown,
    /// One is stored for this account (persona or account name).
    Account(String),
}

/// Where one program keeps its account.
#[derive(Clone)]
pub struct AccountStore {
    app: App,
    path: PathBuf,
    secrets: Arc<dyn SecretStore>,
}

impl AccountStore {
    /// The account of `app` in the TOML file `path`, with its tokens in `secrets`.
    pub fn new(app: App, path: impl Into<PathBuf>, secrets: Arc<dyn SecretStore>) -> Self {
        Self {
            app,
            path: path.into(),
            secrets,
        }
    }

    /// The account file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The program this account belongs to.
    pub fn app(&self) -> App {
        self.app
    }

    fn read(&self) -> Result<Option<AccountFile>, Error> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(source) => {
                return Err(Error::Read {
                    path: self.path.clone(),
                    source,
                });
            }
        };
        toml::from_str(&text)
            .map(Some)
            .map_err(|source| Error::Parse {
                path: self.path.clone(),
                source,
            })
    }

    /// Run a blocking secret-store call off the async runtime.
    async fn with_secrets<T: Send + 'static>(
        &self,
        f: impl FnOnce(&dyn SecretStore) -> Result<T, Error> + Send + 'static,
    ) -> Result<T, Error> {
        let secrets = Arc::clone(&self.secrets);
        tokio::task::spawn_blocking(move || f(&*secrets))
            .await
            .map_err(Error::StoreTask)?
    }

    /// The stored session: the account file and its secrets. No session is
    /// `SessionState::default()`. An error means one is stored but can't be read: a broken
    /// file, an unreachable keyring, or a token the store lost.
    pub async fn load(&self) -> Result<SessionState, Error> {
        let Some(account) = self.read()? else {
            return Ok(SessionState::default());
        };
        let (refresh, web) = (account.refresh_token, account.web_token);
        let secrets = match account.steam_id {
            Some(id) if refresh || web => {
                let login = self.app.login_command;
                self.with_secrets(move |store| {
                    let get = |want: bool, key: String| {
                        if !want {
                            return Ok(None);
                        }
                        store
                            .get(&key)?
                            .map(Some)
                            .ok_or_else(|| Error::SecretMissing {
                                secret: key.split(':').next().unwrap_or("token").to_owned(),
                                place: store.describe(),
                                login,
                            })
                    };
                    Ok((
                        get(refresh, refresh_token_key(id))?,
                        get(web, web_token_key(id))?,
                    ))
                })
                .await?
            }
            _ => (None, None),
        };
        Ok(SessionState {
            account_name: account.account_name,
            persona_name: account.persona_name,
            steam_id: account.steam_id,
            refresh_token: secrets.0.map(SecretString::from),
            client_instance_id: account.client_instance_id,
            web_token: secrets.1.map(SecretString::from),
        })
    }

    /// Store `session`: its tokens in the secret store, the rest in the account file. Never
    /// writes a token to a file; without a working store this fails. Also removes the tokens
    /// of an account this one replaces.
    pub async fn save(&self, session: &SessionState) -> Result<(), Error> {
        let kept = |token: &Option<SecretString>| {
            token
                .clone()
                .filter(|t| !t.expose_secret().trim().is_empty())
        };
        let (refresh, web) = (kept(&session.refresh_token), kept(&session.web_token));
        let steam_id = session.steam_id;
        if (refresh.is_some() || web.is_some()) && steam_id.is_none() {
            return Err(Error::TokenWithoutSteamId);
        }
        let file = AccountFile {
            account_name: session.account_name.clone(),
            persona_name: session.persona_name.clone(),
            steam_id,
            client_instance_id: session.client_instance_id,
            refresh_token: refresh.is_some(),
            web_token: web.is_some(),
        };
        let previous = self.read().ok().flatten().and_then(|a| a.steam_id);
        self.with_secrets(move |store| {
            if let Some(id) = steam_id {
                for (key, token) in [(refresh_token_key(id), refresh), (web_token_key(id), web)] {
                    match token {
                        Some(token) => store.set(&key, token.expose_secret())?,
                        None => store.delete(&key)?,
                    }
                }
            }
            if let Some(old) = previous.filter(|old| Some(*old) != steam_id) {
                for key in [refresh_token_key(old), web_token_key(old)] {
                    if let Err(e) = store.delete(&key) {
                        tracing::warn!("could not remove {key}: {e}");
                    }
                }
            }
            Ok(())
        })
        .await?;
        write_atomic(&self.path, &toml::to_string(&file)?).map_err(|source| Error::Write {
            path: self.path.clone(),
            source,
        })
    }

    /// Forget the stored session: its secrets and the account file.
    pub async fn delete(&self) -> Result<(), Error> {
        if let Some(id) = self.read().ok().flatten().and_then(|a| a.steam_id) {
            self.with_secrets(move |store| {
                store.delete(&refresh_token_key(id))?;
                store.delete(&web_token_key(id))
            })
            .await?;
        }
        match std::fs::remove_file(&self.path) {
            Err(source) if source.kind() != std::io::ErrorKind::NotFound => Err(Error::Remove {
                path: self.path.clone(),
                source,
            }),
            _ => Ok(()),
        }
    }

    /// Who the account file says is signed in, without touching the secret store.
    pub fn stored(&self) -> StoredAccount {
        classify(self.read().ok().flatten())
    }
}

fn classify(account: Option<AccountFile>) -> StoredAccount {
    let Some(account) = account else {
        return StoredAccount::None;
    };
    match account.name() {
        Some(name) => StoredAccount::Account(name.to_owned()),
        None if account.refresh_token || account.web_token => StoredAccount::Unknown,
        None => StoredAccount::None,
    }
}

/// Write through a temporary file beside `path`, so a reader never sees half of it. A
/// symlink is followed, not replaced. The file is private to the user: it names the account.
fn write_atomic(path: &Path, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;

    let path = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let dir = path.parent().unwrap_or(Path::new("."));
    std::fs::create_dir_all(dir)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    // A fresh file, never a leftover with other permissions.
    let _ = std::fs::remove_file(&tmp);
    let written = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&tmp)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .and_then(|()| std::fs::rename(&tmp, &path));
    if written.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    written
}

#[cfg(test)]
mod tests;
