//! What the collections overlay says: the name prompt, or the collections with their
//! sizes, then the delete question, the job's status or the keys.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::keymap::{CollectionsAction as C, hints, key_of};

#[cfg(test)]
mod tests;

const TITLE: &str = "Collections";

/// The overlay's lines.
pub fn build(browser: &Browser) -> Props {
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    if let Some(input) = &browser.collections_input {
        let (label, hint) = match &browser.collections_renaming {
            Some(old) => (
                format!("Rename \"{old}\" to: "),
                "Enter to rename · Esc to cancel",
            ),
            None => (
                "New collection name: ".to_string(),
                "Enter to create · Esc to cancel",
            ),
        };
        lines.push(vec![
            Seg::new(label, Tone::Label),
            Seg::new(input.clone(), Tone::Accent),
            Seg::new("_", Tone::Key),
        ]);
        lines.push(Vec::new());
        if !browser.collections_status.is_empty() {
            lines.push(vec![Seg::new(
                browser.collections_status.clone(),
                Tone::Warning,
            )]);
        }
        lines.push(vec![Seg::new(hint, Tone::Dim)]);
        return Props {
            title: TITLE.into(),
            lines,
        };
    }
    if browser.collections.is_empty() {
        let empty = match key_of(C::New) {
            key if key.is_empty() => "No collections.".to_string(),
            key => format!("No collections. [{key}] to create one."),
        };
        lines.push(vec![Seg::new(empty, Tone::Dim)]);
    } else {
        for (i, c) in browser.collections.iter().enumerate() {
            let selected = i == browser.collections_index;
            let tone = if selected {
                Tone::Selection
            } else {
                Tone::Value
            };
            let count = c
                .count
                .map(|n| n.to_string())
                .unwrap_or_else(|| c.app_ids.len().to_string());
            let kind = if c.dynamic { " · dynamic" } else { "" };
            lines.push(vec![
                Seg::new(selection_marker(selected), tone),
                Seg::new(c.name.clone(), tone),
                Seg::new("  ", Tone::Plain),
                Seg::new(format!("{count} games{kind}"), Tone::Dim),
            ]);
        }
    }
    lines.push(Vec::new());
    if let Some(name) = &browser.collections_delete {
        lines.push(vec![Seg::new(
            format!("Delete the collection \"{name}\"? Its games stay in your library."),
            Tone::Warning,
        )]);
        lines.push(vec![Seg::new("[y] yes  [n] no", Tone::Dim)]);
        return Props {
            title: TITLE.into(),
            lines,
        };
    }
    let status = if !browser.collections_status.is_empty() {
        browser.collections_status.clone()
    } else {
        hints(&[
            (key_of(C::Add), "add game"),
            (key_of(C::Remove), "remove game"),
            (key_of(C::New), "new"),
            (key_of(C::Rename), "rename"),
            (key_of(C::Delete), "delete"),
            (key_of(C::Pull), "pull"),
            (key_of(C::Push), "push"),
            (key_of(C::Sync), "sync"),
            ("Esc".to_string(), "close"),
        ])
    };
    lines.push(vec![Seg::new(status, Tone::Dim)]);
    Props {
        title: TITLE.into(),
        lines,
    }
}
