//! What the Friends panel says: the count and the keys in the title, then the friends
//! in view, or why there are none.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::keymap::{FriendsAction as Fr, LibraryAction, key_of};

#[cfg(test)]
mod tests;

/// The panel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendsVm {
    /// The panel's title.
    pub title: String,
    /// What the panel says without friends; `None` when it has some.
    pub empty: Option<String>,
    /// The friends in view.
    pub lines: Vec<Vec<Seg>>,
}

/// The panel, showing `visible_rows` friends with the highlighted one in view.
pub fn build(browser: &Browser, visible_rows: usize) -> FriendsVm {
    let items = &browser.friends;
    let len = items.len();
    let focused = browser.friends_focused();
    let title = if focused {
        match key_of(Fr::ChatWindow) {
            key if key.is_empty() => format!("● Friends ({len})"),
            key => format!("● Friends ({len}) · chat [{key}] window"),
        }
    } else {
        match key_of(LibraryAction::Friends) {
            key if key.is_empty() => format!("Friends ({len})"),
            key => format!("Friends ({len}) — [{key}] focus"),
        }
    };
    if items.is_empty() {
        let empty = if browser.friends_loading {
            "Loading friends…".to_string()
        } else {
            match key_of(LibraryAction::Friends) {
                key if key.is_empty() => "Open the Friends tab to load friends.".to_string(),
                key => format!("Press [{key}] to load friends."),
            }
        };
        return FriendsVm {
            title,
            empty: Some(empty),
            lines: Vec::new(),
        };
    }
    let start = if visible_rows == 0 {
        0
    } else if browser.friends_index >= visible_rows {
        browser.friends_index + 1 - visible_rows
    } else {
        0
    };
    let lines = items
        .iter()
        .enumerate()
        .skip(start)
        .take(visible_rows)
        .map(|(i, f)| {
            let selected = i == browser.friends_index;
            let online = f.is_online();
            let name_tone = match (selected, focused, online) {
                (true, true, _) => Tone::Selection,
                (true, false, _) | (false, _, true) => Tone::Value,
                (false, _, false) => Tone::Dim,
            };
            let mut segs = vec![
                Seg::new(selection_marker(selected), Tone::Accent),
                Seg::new("● ", if online { Tone::Good } else { Tone::Dim }),
                Seg::new(f.display_name(), name_tone),
            ];
            if let Some(game) = f.current_game() {
                segs.push(Seg::new(format!(" — {}", game), Tone::Accent));
            }
            segs
        })
        .collect();
    FriendsVm {
        title,
        empty: None,
        lines,
    }
}
