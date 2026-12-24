use super::*;
use crate::{Memory, TEST_APP};

const SECRET: &str = "eyJTOP-SECRET-TOKEN-VALUE";

fn store(dir: &Path) -> (AccountStore, Arc<Memory>) {
    let secrets = Arc::new(Memory::default());
    let path = dir.join("state/account.toml");
    (AccountStore::new(TEST_APP, path, secrets.clone()), secrets)
}

fn session(id: u64) -> SessionState {
    SessionState {
        account_name: Some("acct".into()),
        persona_name: Some("Persona".into()),
        steam_id: Some(id),
        refresh_token: Some(SECRET.into()),
        web_token: Some("web-secret".into()),
        client_instance_id: None,
    }
}

fn exposed(token: &Option<SecretString>) -> Option<&str> {
    token.as_ref().map(ExposeSecret::expose_secret)
}

#[tokio::test]
async fn a_session_round_trips_with_its_tokens_only_in_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = store(dir.path());
    assert_eq!(store.load().await.unwrap().steam_id, None);
    assert_eq!(store.stored(), StoredAccount::None);

    store.save(&session(1)).await.unwrap();
    let text = std::fs::read_to_string(store.path()).unwrap();
    assert!(
        !text.contains(SECRET) && !text.contains("web-secret"),
        "{text}"
    );
    assert!(text.contains("refresh_token = true"), "{text}");

    let back = store.load().await.unwrap();
    assert_eq!(exposed(&back.refresh_token), Some(SECRET));
    assert_eq!(exposed(&back.web_token), Some("web-secret"));
    assert_eq!(store.stored(), StoredAccount::Account("Persona".into()));

    store.delete().await.unwrap();
    store.delete().await.unwrap();
    assert_eq!(store.stored(), StoredAccount::None);
}

#[tokio::test]
async fn a_token_the_store_lost_is_an_error_not_a_logout() {
    let dir = tempfile::tempdir().unwrap();
    let (store, secrets) = store(dir.path());
    store.save(&session(1)).await.unwrap();
    secrets.delete(&web_token_key(1)).unwrap();
    let error = store.load().await.unwrap_err().to_string();
    assert!(
        error.contains("web-token") && error.contains("test-app login"),
        "{error}"
    );
}

#[tokio::test]
async fn another_account_replaces_the_tokens_of_the_last() {
    let dir = tempfile::tempdir().unwrap();
    let (store, secrets) = store(dir.path());
    store.save(&session(1)).await.unwrap();
    store.save(&session(2)).await.unwrap();
    assert_eq!(secrets.get(&refresh_token_key(1)).unwrap(), None);
    assert_eq!(secrets.get(&web_token_key(1)).unwrap(), None);
    assert!(secrets.get(&refresh_token_key(2)).unwrap().is_some());
}

#[tokio::test]
async fn a_token_needs_a_steam_id() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = store(dir.path());
    let error = store
        .save(&SessionState {
            refresh_token: Some("t".into()),
            ..SessionState::default()
        })
        .await
        .unwrap_err();
    assert!(matches!(error, Error::TokenWithoutSteamId), "{error}");
    assert!(!store.path().exists());
}

#[tokio::test]
async fn a_broken_account_file_is_named() {
    let dir = tempfile::tempdir().unwrap();
    let (store, _) = store(dir.path());
    std::fs::create_dir_all(store.path().parent().unwrap()).unwrap();
    std::fs::write(store.path(), "steam_id = \"no\"").unwrap();
    let error = store.load().await.unwrap_err();
    assert!(error.to_string().contains("account.toml"), "{error}");
}

#[test]
fn a_write_follows_a_symlink_and_is_private() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let (real, link) = (dir.path().join("real.toml"), dir.path().join("link.toml"));
    std::fs::write(&real, "old").unwrap();
    std::os::unix::fs::symlink(&real, &link).unwrap();
    write_atomic(&link, "new").unwrap();
    assert!(link.is_symlink());
    assert_eq!(std::fs::read_to_string(&real).unwrap(), "new");
    let mode = std::fs::metadata(&real).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(
        std::fs::read_dir(dir.path()).unwrap().count(),
        2,
        "no leftovers"
    );
}

#[test]
fn the_stored_account_prefers_the_persona_name() {
    let account = |persona: Option<&str>, name: Option<&str>, token: bool| AccountFile {
        persona_name: persona.map(Into::into),
        account_name: name.map(Into::into),
        refresh_token: token,
        ..AccountFile::default()
    };
    let name = |name: &str| StoredAccount::Account(name.into());
    assert_eq!(
        classify(Some(account(Some("P"), Some("a"), true))),
        name("P")
    );
    assert_eq!(
        classify(Some(account(Some(" "), Some("a"), true))),
        name("a")
    );
    assert_eq!(
        classify(Some(account(None, None, true))),
        StoredAccount::Unknown
    );
    assert_eq!(
        classify(Some(account(None, None, false))),
        StoredAccount::None
    );
}

#[test]
fn debug_output_never_shows_a_token() {
    let session = session(1);
    let debug = format!("{session:?} {session:#?}");
    assert!(!debug.contains(SECRET), "{debug}");
}
