//! What the running games overlay says: the stop key in the title, and a row per game
//! with its pid.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::pick_list::{Props, Row};
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::keymap::{RunningAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    Props {
        title: format!(
            "Running ({})",
            hints(&[(key_of(RunningAction::Stop), "stop")])
        ),
        rows: browser
            .running
            .iter()
            .enumerate()
            .map(|(i, entry)| Row {
                selected: i == browser.running_index,
                label: Seg::new(entry.name.clone(), Tone::Good),
                rest: vec![
                    Seg::new("  ", Tone::Plain),
                    Seg::new(format!("pid {}", entry.pid), Tone::Dim),
                ],
            })
            .collect(),
        empty: "No games running.".into(),
    }
}
