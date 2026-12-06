//! The add-friend prompt: type a SteamID64, profile URL or vanity name, `Enter` looks it
//! up, `a` sends the friend request to who was found (the prompt stays open to show
//! how it went), `Esc` cancels. Its state is the Friends panel's.
//!
//! ```text
//! ╭Add friend ([Enter] search, [a] send request, [Esc] cancel)╮
//! │Friend (SteamID64 / profile URL / vanity):                 │
//! │ferris_                                                    │
//! │                                                           │
//! │Resolved: Ferris  (76561190000000000)                      │
//! │Press [a] to send the friend request.                      │
//! ╰───────────────────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::keymap::Key;

/// Keys in the add-friend prompt: type, search, send the request, cancel.
pub(crate) fn key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Add-friend prompt: type the reference, Enter to resolve
    // it via `friends search`, a to send the request via
    // `friends add` (kept open to show status), Esc to cancel.
    match input {
        KeyCode::Esc => browser.close_friend_add(),
        KeyCode::Char('\n') | KeyCode::Enter => browser.friend_search(),
        KeyCode::Char('a') => browser.friend_add_confirm(),
        KeyCode::Backspace => browser.friend_add_pop(),
        KeyCode::Char(c) => browser.friend_add_push(c),
        _ => {}
    }
}
