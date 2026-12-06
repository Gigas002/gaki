//! What the add-friend prompt says: the query with a caret, the request's status, and
//! who the query resolved to.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;

#[cfg(test)]
mod tests;

/// The prompt's lines.
pub fn build(browser: &Browser) -> Props {
    let mut lines = vec![
        vec![Seg::new(
            "Friend (SteamID64 / profile URL / vanity):",
            Tone::Value,
        )],
        vec![
            Seg::new(browser.friend_add_query.clone(), Tone::Accent),
            Seg::new("_", Tone::Cursor),
        ],
    ];
    let status = browser
        .friend_add_status
        .lock()
        .map(|s| s.clone())
        .unwrap_or_default();
    if !status.is_empty() {
        lines.push(Vec::new());
        lines.push(vec![Seg::new(status, Tone::Status)]);
    }
    if let Some(found) = &browser.friend_search_result {
        lines.push(Vec::new());
        lines.push(vec![
            Seg::new("Resolved: ", Tone::Dim),
            Seg::new(found.display_name(), Tone::Heading),
            Seg::new(format!("  ({})", found.steam_id), Tone::Dim),
        ]);
        lines.push(vec![Seg::new(
            "Press [a] to send the friend request.",
            Tone::Dim,
        )]);
    }
    Props {
        title: "Add friend ([Enter] search, [a] send request, [Esc] cancel)".into(),
        lines,
    }
}
