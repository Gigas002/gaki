//! What the branches overlay says: the switch key in the title, a row per branch with
//! the active one marked and its description.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::pick_list::{Props, Row};
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::Branch;
use crate::keymap::{BranchesAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    Props {
        title: format!(
            "Branches ({})",
            hints(&[(key_of(BranchesAction::Switch), "switch")])
        ),
        rows: browser
            .branches
            .iter()
            .enumerate()
            .map(|(i, entry)| row(entry, i == browser.branch_index))
            .collect(),
        empty: "No branches.".into(),
    }
}

/// One branch: its name, `●` when it's the active one, its description if any.
fn row(entry: &Branch, selected: bool) -> Row {
    let mut rest = Vec::new();
    if entry.active {
        rest.push(Seg::new("  ", Tone::Plain));
        rest.push(Seg::new("●", Tone::Good));
    }
    if !entry.description.is_empty() {
        rest.push(Seg::new("  ", Tone::Plain));
        rest.push(Seg::new(entry.description.clone(), Tone::Dim));
    }
    Row {
        selected,
        label: Seg::new(entry.name.clone(), Tone::Value),
        rest,
    }
}
