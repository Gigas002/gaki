//! The move, relink and import prompts for the highlighted game's install: type a
//! library folder, `Enter` starts the job (the prompt stays open to show how it goes),
//! `Esc` cancels. Their state, and the background job they start, are
//! `app::browser::relocate`'s.
//!
//! ```text
//! ╭Move install ([Enter] confirm, [Esc] cancel)──╮
//! │Destination library folder:                   │
//! │/mnt/games_                                   │
//! │                                              │
//! │Moving…                                       │
//! ╰──────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::keymap::Key;

/// Which prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Prompt {
    /// Move the install to another library.
    Move,
    /// Point the install at a copy already in another library.
    Relink,
    /// Register files already on disk as the install.
    Import,
}

/// Keys in `prompt`: type, erase, `Enter` to run, `Esc` to cancel.
pub(crate) fn key(browser: &mut Browser, prompt: Prompt, key: Key) {
    let input = key.code;
    match prompt {
        Prompt::Move => match input {
            KeyCode::Esc => browser.close_move(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.do_move(),
            KeyCode::Backspace => browser.move_pop(),
            KeyCode::Char(c) => browser.move_push(c),
            _ => {}
        },
        Prompt::Relink => match input {
            KeyCode::Esc => browser.close_relink(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.do_relink(),
            KeyCode::Backspace => browser.relink_pop(),
            KeyCode::Char(c) => browser.relink_push(c),
            _ => {}
        },
        Prompt::Import => match input {
            KeyCode::Esc => browser.close_import(),
            KeyCode::Char('\n') | KeyCode::Enter => browser.do_import(),
            KeyCode::Backspace => browser.import_pop(),
            KeyCode::Char(c) => browser.import_push(c),
            _ => {}
        },
    }
}
