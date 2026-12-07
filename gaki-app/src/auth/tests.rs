use super::*;

#[test]
fn guard_code_names_match_the_json_protocol() {
    assert_eq!(GuardCode::Email.as_str(), "email");
    assert_eq!(GuardCode::Device.as_str(), "device");
}

/// `{:?}` of a password login shows no password.
#[test]
fn a_password_login_never_shows_its_password() {
    const SECRET: &str = "eyJTOP-SECRET-TOKEN-VALUE";
    let login = PasswordLogin {
        username: "acct".into(),
        password: SECRET.to_owned().into(),
        guard_code: None,
        read_code_from_stdin: false,
        timeout: None,
    };
    let debug = format!("{login:?}");
    assert!(
        !debug.contains(SECRET),
        "PasswordLogin leaks a secret: {debug}"
    );
}
