//! What the Actions menu says: the keys or the filter, then the matching actions under
//! their categories, each with its library key; the game's name in the title.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::keymap::{ActionsMenuAction, key_of};

#[cfg(test)]
mod tests;

/// The menu's title and lines.
pub fn build(browser: &Browser) -> Props {
    let rows = browser.filtered_actions();
    let header = if browser.actions_filter.is_empty() {
        match key_of(ActionsMenuAction::Run) {
            key if key.is_empty() => "type to filter · ↑↓ move · Esc close".to_string(),
            key => format!("type to filter · ↑↓ move · {key} select · Esc close"),
        }
    } else {
        format!("filter: {}", browser.actions_filter)
    };
    let mut lines = vec![vec![Seg::new(header, Tone::Dim)], Vec::new()];
    if rows.is_empty() {
        lines.push(vec![Seg::new("No matching actions.", Tone::Dim)]);
    } else {
        let mut current_category = "";
        for (i, row) in rows.iter().enumerate() {
            if row.category != current_category {
                current_category = row.category;
                lines.push(vec![Seg::new(current_category, Tone::Title)]);
            }
            let selected = i == browser.actions_index;
            let tone = if selected {
                Tone::Selection
            } else {
                Tone::Value
            };
            let mut segs = vec![
                Seg::new(selection_marker(selected), tone),
                Seg::new(row.label, tone),
            ];
            let key = row.key();
            if !key.is_empty() {
                segs.push(Seg::new("  ", Tone::Plain));
                segs.push(Seg::new(format!("[{key}]"), Tone::Dim));
            }
            lines.push(segs);
        }
    }
    let title = match browser.selected() {
        Some(game) => format!("Actions — {}", game.name),
        None => "Actions".to_string(),
    };
    Props { title, lines }
}
