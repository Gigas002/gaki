//! What the account overlay says: the log-out key in the title and a labelled row per
//! fact about the account, or that there's none.

use crate::app::browser::Browser;
use crate::keymap::{AccountAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountVm {
    /// The panel's title, with the log-out key.
    pub title: String,
    /// `(label, value)` rows; empty without account information.
    pub rows: Vec<(String, String)>,
    /// What the overlay says without account information.
    pub empty: String,
}

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> AccountVm {
    let rows = match &browser.account_info {
        Some(info) => vec![
            ("Player", info.display_name()),
            ("Login", info.account_name.clone()),
            ("SteamID", info.steam_id.to_string()),
            ("Country", info.country.clone()),
            (
                "Email",
                format!(
                    "{} ({})",
                    info.email,
                    if info.email_validated {
                        "validated"
                    } else {
                        "unvalidated"
                    }
                ),
            ),
            ("Devices", info.authed_machines.to_string()),
            ("VAC bans", info.vac_bans.to_string()),
        ]
        .into_iter()
        .map(|(label, value)| (label.to_string(), value))
        .collect(),
        None => Vec::new(),
    };
    AccountVm {
        title: format!(
            "Account ({} — any other key closes)",
            hints(&[(key_of(AccountAction::LogOut), "log out")])
        ),
        rows,
        empty: "No account information".into(),
    }
}
