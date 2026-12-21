//! What the versions overlay says: the pin state and install path, a row per depot's
//! manifest, then the downgrade prompt, the job's status or the keys.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::DepotManifestInfo;
use crate::keymap::{VersionsAction as V, hints, key_of};
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

/// The overlay's lines.
pub fn build(browser: &Browser) -> Props {
    let pin = if browser.is_pinned() {
        Seg::new("PINNED (updates held)", Tone::ItemFailed)
    } else {
        Seg::new("not pinned", Tone::Dim)
    };
    let mut lines = vec![vec![Seg::new("Version pin: ", Tone::Label), pin]];
    if let Some(av) = &browser.versions_available
        && let Some(path) = &av.install_path
    {
        lines.push(vec![
            Seg::new("Installed at: ", Tone::Label),
            Seg::new(path.clone(), Tone::Dim),
        ]);
    }
    lines.push(Vec::new());
    if browser.versions_manifests.is_empty() {
        lines.push(vec![Seg::new(
            "No depot manifests (the game may not be installed or owned).",
            Tone::Dim,
        )]);
    } else {
        let pinned = browser
            .versions_available
            .as_ref()
            .map(|a| &a.pinned_manifests);
        for (i, m) in browser.versions_manifests.iter().enumerate() {
            let pinned_to = pinned.and_then(|pm| pm.get(&m.depot_id.to_string()).copied());
            lines.push(row(m, pinned_to, i == browser.versions_index));
        }
    }
    lines.push(Vec::new());
    if let Some(input) = &browser.versions_input {
        lines.push(vec![
            Seg::new("Downgrade highlighted depot to manifest id: ", Tone::Label),
            Seg::new(input.clone(), Tone::Accent),
            Seg::new("_", Tone::Key),
        ]);
        lines.push(vec![Seg::new("Enter to start · Esc to cancel", Tone::Dim)]);
        if let Some(m) = browser.selected_manifest() {
            lines.push(vec![Seg::new(
                format!(
                    "Older ids: {}",
                    gaki_core::core::steam_urls::steamdb_depot_url(m.depot_id)
                ),
                Tone::Dim,
            )]);
        }
    } else {
        let status = if !browser.versions_status.is_empty() {
            browser.versions_status.clone()
        } else if let Some(busy) = browser.downgrade_busy_text() {
            busy
        } else {
            hints(&[
                (key_of(V::Pin), "pin"),
                (key_of(V::Unpin), "unpin"),
                (key_of(V::Downgrade), "downgrade selected"),
                (key_of(V::SteamDb), "SteamDB"),
                ("Esc".to_string(), "close"),
            ])
        };
        lines.push(vec![Seg::new(status, Tone::Dim)]);
    }
    Props {
        title: "Versions & pinning".into(),
        lines,
    }
}

/// One depot: its name and id, the manifest, the size, and the manifest it's pinned
/// to (just "pinned" when that's this one).
fn row(m: &DepotManifestInfo, pinned_to: Option<u64>, selected: bool) -> Vec<Seg> {
    let tone = if selected {
        Tone::Selection
    } else {
        Tone::Value
    };
    let name = match m.depot_name.as_deref() {
        Some(n) if !n.is_empty() => format!("{} ({})", n, m.depot_id),
        _ => m.depot_id.to_string(),
    };
    let pin_note = pinned_to
        .map(|mid| {
            if mid == m.manifest_id {
                " · pinned".to_string()
            } else {
                format!(" · pinned {mid}")
            }
        })
        .unwrap_or_default();
    vec![
        Seg::new(selection_marker(selected), tone),
        Seg::new(name, tone),
        Seg::new("  ", Tone::Plain),
        Seg::new(format!("manifest {}", m.manifest_id), Tone::Dim),
        Seg::new("  ", Tone::Plain),
        Seg::new(convert(m.size as f64), Tone::Dim),
        Seg::new(pin_note, Tone::Warning),
    ]
}
