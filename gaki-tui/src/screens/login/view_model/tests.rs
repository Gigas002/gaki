use super::*;

#[test]
fn the_guard_prompt_names_where_the_code_comes_from() {
    assert_eq!(
        login_guard("email".into(), "AB".into()).title,
        "Enter the Steam Guard code emailed to you (Enter to submit, Esc to cancel)"
    );
    assert!(
        login_guard(String::new(), String::new())
            .title
            .starts_with("Enter your Steam Guard code")
    );
}

#[test]
fn the_password_is_masked() {
    assert_eq!(login_pass(4).content, "****");
}

#[test]
fn loading_counts_up_or_says_it_is_calculating() {
    assert_eq!(loaded(1, 4).content, "Loading %25.0");
    assert_eq!(loaded(0, -1).content, "Calculating...");
}

#[test]
fn a_reauth_offers_the_way_back() {
    let landing = login_landing(Some("expired".into()), Some("Inventory"));
    assert!(
        landing
            .content
            .starts_with(" Sign in again to open the Inventory")
    );
    assert!(landing.content.contains("\n expired\n"));
    assert!(landing.content.contains("[Esc]    back to the library"));
    let plain = login_landing(None, None);
    assert!(plain.content.starts_with(" No Steam session found."));
    assert!(!plain.content.contains("[Esc]"));
}

#[test]
fn startup_is_the_splash_over_the_welcome() {
    let vm = startup();
    assert_eq!(vm.top, Top::Splash);
    assert_eq!(vm.help.title, "Welcome");
}
