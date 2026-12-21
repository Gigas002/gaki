use super::*;
use crate::app::steam::Account;

fn account(email_validated: bool) -> Account {
    Account {
        steam_id: 76561190000000000,
        account_name: "ferris".into(),
        persona_name: Some("Ferris".into()),
        country: "DE".into(),
        email: "f@example.com".into(),
        email_validated,
        authed_machines: 2,
        vac_bans: 0,
    }
}

#[test]
fn the_rows_name_each_fact() {
    let mut browser = Browser::new(vec![]);
    browser.account_info = Some(account(true));
    let vm = build(&browser);
    let labels: Vec<&str> = vm.rows.iter().map(|(l, _)| l.as_str()).collect();
    assert_eq!(
        labels,
        [
            "Player", "Login", "SteamID", "Country", "Email", "Devices", "VAC bans"
        ]
    );
    assert_eq!(vm.rows[1].1, "ferris");
    assert_eq!(vm.rows[4].1, "f@example.com (validated)");
}

#[test]
fn an_unvalidated_email_says_so() {
    let mut browser = Browser::new(vec![]);
    browser.account_info = Some(account(false));
    assert_eq!(build(&browser).rows[4].1, "f@example.com (unvalidated)");
}

#[test]
fn no_information_leaves_no_rows() {
    let vm = build(&Browser::new(vec![]));
    assert!(vm.rows.is_empty());
    assert_eq!(vm.empty, "No account information");
    assert_eq!(
        vm.title,
        format!(
            "Account ({} — any other key closes)",
            hints(&[(key_of(AccountAction::LogOut), "log out")])
        )
    );
}
