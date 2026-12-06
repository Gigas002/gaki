//! What the DLC overlay says: the keys in the title, a row per DLC with its state.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::pick_list::{Props, Row};
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::Dlc;
use crate::keymap::{DlcAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    Props {
        title: format!(
            "DLC ({})",
            hints(&[
                (key_of(DlcAction::Enable), "enable"),
                (key_of(DlcAction::Disable), "disable")
            ])
        ),
        rows: browser
            .dlc
            .iter()
            .enumerate()
            .map(|(i, entry)| row(entry, i == browser.dlc_index))
            .collect(),
        empty: "No DLC.".into(),
    }
}

/// One DLC: its name, then its state (disabled before installed before owned).
fn row(entry: &Dlc, selected: bool) -> Row {
    let (state, tone) = if entry.is_disabled() {
        ("disabled", Tone::Disabled)
    } else if entry.is_installed() {
        ("installed", Tone::Good)
    } else if entry.is_owned() {
        ("owned", Tone::Value)
    } else {
        ("not owned", Tone::Dim)
    };
    Row {
        selected,
        label: Seg::new(entry.display_name(), Tone::Value),
        rest: vec![
            Seg::new("  ", Tone::Plain),
            Seg::new(format!("[{state}]"), tone),
        ],
    }
}
