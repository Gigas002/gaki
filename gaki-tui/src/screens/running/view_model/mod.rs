//! What the running games overlay says: the stop key in the title, and a row per game
//! with its pid and whether it's highlighted.

use crate::app::browser::Browser;
use crate::keymap::{RunningAction, hints, key_of};

#[cfg(test)]
mod tests;

/// A running game's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// The game's name.
    pub name: String,
    /// `pid <n>`.
    pub pid: String,
    /// Whether it's the highlighted row.
    pub selected: bool,
}

/// The overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunningVm {
    /// The panel's title, with the stop key.
    pub title: String,
    /// The games; empty when none runs.
    pub rows: Vec<Row>,
    /// What an empty list says.
    pub empty: String,
}

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> RunningVm {
    RunningVm {
        title: format!(
            "Running ({})",
            hints(&[(key_of(RunningAction::Stop), "stop")])
        ),
        rows: browser
            .running
            .iter()
            .enumerate()
            .map(|(i, entry)| Row {
                name: entry.name.clone(),
                pid: format!("pid {}", entry.pid),
                selected: i == browser.running_index,
            })
            .collect(),
        empty: "No games running.".into(),
    }
}
