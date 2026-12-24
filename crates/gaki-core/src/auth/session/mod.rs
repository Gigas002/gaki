//! The stored session: `account.toml` plus the secrets in the
//! [`super::store::session_store`], and what an older gaki left behind.

use super::store::{APP, LEGACY_SESSION_KEY, session_store};
use crate::core::models::SessionState;
use anyhow::{Result, anyhow};
use gaki_steam_session::{AccountStore, StoredAccount};
use std::path::PathBuf;

const ACCOUNT_FILE: &str = "account.toml";
/// Where gaki kept the whole session, tokens included, before 5.9.
const LEGACY_SESSION_FILE: &str = "session.json";

/// `account.toml`: under `$XDG_STATE_HOME/gaki`, or in the config dir when one
/// is set for the process (`--config-dir`, tests), so an isolated config dir
/// has its own account.
pub fn account_path() -> Result<PathBuf> {
    use crate::core::config::{config_dir, config_dir_override, state_dir};
    let dir = if config_dir_override().is_some() || cfg!(test) {
        config_dir()?
    } else {
        state_dir()?
    };
    Ok(dir.join(ACCOUNT_FILE))
}

fn legacy_session_path() -> Result<PathBuf> {
    Ok(crate::core::config::config_dir()?.join(LEGACY_SESSION_FILE))
}

/// Built on each use: the config dir can be set after the process started.
fn account_store() -> Result<AccountStore> {
    Ok(AccountStore::new(APP, account_path()?, session_store()))
}

/// The stored session: `account.toml` and its secrets. No session is
/// `SessionState::default()`. An error means one is stored but can't be
/// read: a broken `account.toml`, an unreachable keyring, a token the store
/// lost, or a `session.json` from before the keyring.
pub async fn load_session() -> Result<SessionState> {
    let store = account_store()?;
    if !store.path().exists() && legacy_session_path()?.exists() {
        return Err(anyhow!(
            "session.json is from an older gaki, which kept the token in a file; \
             tokens now live in the OS keyring. Run `gaki-cli login` once"
        ));
    }
    Ok(store.load().await?)
}

/// Store `session`: its tokens in the secret store, the rest in
/// `account.toml`. Never writes a token to a file; without a working store
/// this fails. Also removes what an older gaki left (`session.json` and its
/// keyring key) and the tokens of an account this one replaces.
pub async fn save_session(session: &SessionState) -> Result<()> {
    account_store()?.save(session).await?;
    let removed = tokio::task::spawn_blocking(|| session_store().delete(LEGACY_SESSION_KEY)).await;
    if let Ok(Err(e)) = removed {
        tracing::debug!("could not remove the old session key: {e}");
    }
    remove_legacy_file();
    Ok(())
}

fn remove_legacy_file() {
    if let Ok(path) = legacy_session_path()
        && path.exists()
    {
        match std::fs::remove_file(&path) {
            Ok(()) => tracing::info!("removed the old {}", path.display()),
            Err(e) => tracing::warn!("could not remove {}: {e}", path.display()),
        }
    }
}

/// Forget the stored session: its secrets, `account.toml`, and an old
/// `session.json`.
pub async fn delete_session() -> Result<()> {
    account_store()?.delete().await?;
    remove_legacy_file();
    Ok(())
}

/// Who `account.toml` says is signed in, without touching the keyring.
pub fn stored_account() -> StoredAccount {
    account_store().map_or(StoredAccount::None, |store| store.stored())
}

#[cfg(test)]
mod tests;
