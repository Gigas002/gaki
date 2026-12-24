use super::*;
use crate::{Memory, TEST_APP};

#[test]
fn one_nonzero_logon_id_per_process() {
    let id = logon_id();
    assert_ne!(id, 0, "0 is steam-vent's shared default");
    assert_eq!(logon_id(), id);
}

#[test]
fn the_built_in_servers_all_parse() {
    assert_eq!(servers::built_in().len(), 5);
}

#[test]
fn closed_connections_are_told_from_refusals() {
    assert!(is_closed_connection("request failed: Closed connection"));
    assert!(is_closed_connection("Broken pipe (os error 32)"));
    assert!(!is_closed_connection("api error: AccessDenied"));
}

#[test]
fn only_a_refused_logon_is_final() {
    assert!(is_final(&LoginError::RateLimited.into()));
    assert!(is_final(&LoginError::InvalidCredentials.into()));
    assert!(!is_final(&ConnectionError::Aborted));
}

/// Neither case may reach the network: the session is checked first.
#[tokio::test]
async fn resuming_without_a_usable_session_says_what_to_do() {
    let dir = tempfile::tempdir().unwrap();
    let store = AccountStore::new(
        TEST_APP,
        dir.path().join("account.toml"),
        Arc::new(Memory::default()),
    );
    let connector = Connector::new(TEST_APP);
    let error = connector.resume(&store).await.err().unwrap();
    assert!(matches!(error, Error::NotSignedIn { .. }), "{error}");
    assert!(error.to_string().contains("test-app login"), "{error}");

    store
        .save(&SessionState {
            account_name: Some("acct".into()),
            steam_id: Some(7),
            refresh_token: Some("not a token".into()),
            ..SessionState::default()
        })
        .await
        .unwrap();
    let error = connector.resume(&store).await.err().unwrap();
    assert!(matches!(error, Error::BadToken { .. }), "{error}");
}
