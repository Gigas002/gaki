//! What the depots overlay says: the depots with their sizes and the keys, or (with the
//! `depot` feature) a depot's file view: its entries, the filter, the status, and the
//! prompt being typed or the keys.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::list_panel::{Item, Props};
use gaki_tui_ui::tokens::Tone;

use super::{DepotsView, Load};
use crate::keymap::{DepotsAction as D, hints, key_of};
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn tone(selected: bool) -> Tone {
    if selected {
        Tone::Selection
    } else {
        Tone::Value
    }
}

/// The overlay: the file view when one is open, else the depots.
pub fn build(view: &DepotsView) -> Props {
    #[cfg(feature = "depot")]
    if let Some(files) = &view.files {
        return files::build(files);
    }
    let (title, rows, selected) = depot_rows(view);
    let mut parts = Vec::new();
    if cfg!(feature = "depot") {
        parts.push((key_of(D::Files), "files"));
    }
    parts.push((key_of(D::SteamDb), "SteamDB"));
    parts.push(("Esc".to_string(), "close"));
    Props {
        title,
        rows: rows.into_iter().map(Item::from).collect(),
        selected,
        footer: vec![dim(hints(&parts))],
    }
}

fn depot_rows(view: &DepotsView) -> (String, Vec<Vec<Seg>>, Option<usize>) {
    match &view.list {
        Load::Loading(_) => ("Depots".to_string(), vec![dim("Loading depots…")], None),
        Load::Failed(e) => (
            "Depots".to_string(),
            vec![dim(format!("Couldn't load depots: {e}"))],
            None,
        ),
        Load::Ready(depots) if depots.is_empty() => {
            ("Depots (0)".to_string(), vec![dim("No depots.")], None)
        }
        Load::Ready(depots) => {
            let rows = depots
                .iter()
                .enumerate()
                .map(|(i, depot)| {
                    let selected = i == view.selected;
                    // A depot without a name is called "Depot <id>" already.
                    let label = if depot.name.is_empty() {
                        depot.id.to_string()
                    } else if depot.name == format!("Depot {}", depot.id) {
                        depot.name.clone()
                    } else {
                        format!("{} ({})", depot.name, depot.id)
                    };
                    vec![
                        Seg::new(selection_marker(selected), tone(selected)),
                        Seg::new(label, tone(selected)),
                        Seg::new("  ", Tone::Plain),
                        Seg::new(convert(depot.size as f64), Tone::Dim),
                    ]
                })
                .collect();
            (
                format!("Depots ({})", depots.len()),
                rows,
                Some(view.selected),
            )
        }
    }
}

#[cfg(feature = "depot")]
mod files {
    use super::*;
    use crate::screens::depots::files::{FilesInput, FilesView};
    use gaki_app::depot::EntryKind;

    /// A depot's file view.
    pub(super) fn build(view: &FilesView) -> Props {
        let name = if view.depot_name.is_empty() {
            view.depot_id.to_string()
        } else {
            format!("{} ({})", view.depot_name, view.depot_id)
        };
        let visible = view.visible();
        let (title, rows, selected) = match &view.listing {
            Load::Loading(_) => (
                format!("{name} · {}", view.branch),
                vec![dim("Loading the manifest…")],
                None,
            ),
            Load::Failed(e) => (
                format!("{name} · {}", view.branch),
                vec![dim(format!("Couldn't load the manifest: {e}"))],
                None,
            ),
            Load::Ready(listing) => {
                let title = format!(
                    "{name} · {} · manifest {} · {} of {}",
                    view.branch,
                    listing.manifest_id,
                    visible.len(),
                    listing.files.len()
                );
                if visible.is_empty() {
                    let message = if listing.files.is_empty() {
                        "The manifest is empty."
                    } else {
                        "Nothing matches the filter."
                    };
                    (title, vec![dim(message)], None)
                } else {
                    let rows = visible
                        .iter()
                        .enumerate()
                        .map(|(i, entry)| {
                            let selected = i == view.selected;
                            let (size, suffix) = match entry.kind {
                                EntryKind::Directory => ("<dir>".to_string(), "/".to_string()),
                                EntryKind::Symlink => (
                                    "<link>".to_string(),
                                    entry
                                        .link_target
                                        .as_ref()
                                        .map(|t| format!(" -> {t}"))
                                        .unwrap_or_default(),
                                ),
                                EntryKind::File => (
                                    convert(entry.size as f64),
                                    if entry.executable { "*" } else { "" }.to_string(),
                                ),
                            };
                            vec![
                                Seg::new(selection_marker(selected), tone(selected)),
                                Seg::new(format!("{size:>10}  "), Tone::Dim),
                                Seg::new(format!("{}{suffix}", entry.path), tone(selected)),
                            ]
                        })
                        .collect();
                    (title, rows, Some(view.selected))
                }
            }
        };
        Props {
            title,
            rows: rows.into_iter().map(Item::from).collect(),
            selected,
            footer: footer(view),
        }
    }

    /// The prompt being typed, or the filter, the status and the keys.
    fn footer(view: &FilesView) -> Vec<Vec<Seg>> {
        let prompt = |label: &str, value: &str, hint: &str| {
            vec![
                vec![
                    Seg::new(label, Tone::Label),
                    Seg::new(value, Tone::Accent),
                    Seg::new("_", Tone::Key),
                ],
                dim(hint),
            ]
        };
        match &view.input {
            Some(FilesInput::Filter) => prompt(
                "Filter: ",
                &view.filter,
                "text matches anywhere, * and ? are wildcards · Enter keep · Esc clear",
            ),
            Some(FilesInput::Branch(text)) => prompt(
                "Branch: ",
                text,
                "Enter load its current manifest · Esc cancel",
            ),
            Some(FilesInput::SaveTo(text)) => prompt(
                "Save to directory: ",
                text,
                "Enter download (never overwrites) · Esc cancel",
            ),
            None => {
                use crate::keymap::{DepotFilesAction as F, OverlayAction as O, pair};
                let mut lines = Vec::new();
                if !view.filter.is_empty() {
                    lines.push(dim(format!("Filter: {}", view.filter)));
                }
                if !view.status.is_empty() {
                    lines.push(vec![Seg::new(view.status.clone(), Tone::Warning)]);
                }
                lines.push(dim(hints(&[
                    (key_of(F::Download), "download"),
                    (key_of(F::Filter), "filter"),
                    (key_of(F::Branch), "branch"),
                    (pair(O::PageUp, O::PageDown), "page"),
                    ("Esc".to_string(), "back"),
                ])));
                lines
            }
        }
    }
}
