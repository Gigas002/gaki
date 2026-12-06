//! The stand-alone chat window: `gaki-tui --chat <steamid> --name <name>`. The
//! Friends panel's "open in new terminal" action (`t`) starts it in a new
//! console window. It reuses the chat widget and the `Browser` chat state.

use ratatui::crossterm::event::KeyCode;

use crate::app::AppResult;
use crate::app::browser::Browser;
use crate::app::terminal::{self, TerminalGuard};
use crate::utils::event::{Event, EventSource, Events};

/// Run a full-screen chat with one friend until Esc, on the terminal's input.
pub fn run(steamid: u64, name: String) -> AppResult {
    run_with(&Events::new(), steamid, name)
}

/// Run the chat over `events` (keys and ticks).
pub fn run_with(events: &dyn EventSource, steamid: u64, name: String) -> AppResult {
    let (_guard, mut terminal) = TerminalGuard::enter(false)?;
    terminal::clear(&mut terminal)?;

    let mut browser = Browser::new(Vec::new());
    browser.chat_steamid = steamid;
    browser.chat_partner = name;
    browser.refresh_chat();

    // Re-fetch history every ~3s (12 ticks at the 250ms tick rate) so incoming
    // messages show up without a fetch on every frame.
    let mut ticks: u32 = 0;
    loop {
        terminal.draw(|frame| {
            let vm = crate::screens::chat::view_model::build(&browser);
            crate::screens::chat::view::window(frame, &vm)
        })?;

        match events.next()? {
            Event::Input(key) if key.is_interrupt() => break,
            Event::Input(key) => match key.code {
                KeyCode::Esc => break,
                KeyCode::Char('\n') | KeyCode::Enter => browser.chat_send(),
                KeyCode::Backspace => browser.chat_pop(),
                KeyCode::Char(c) => browser.chat_push(c),
                _ => {}
            },
            Event::Tick => {
                ticks = ticks.wrapping_add(1);
                if ticks.is_multiple_of(12) {
                    browser.refresh_chat();
                }
            }
        }
    }

    terminal::clear(&mut terminal)?;
    Ok(())
}
