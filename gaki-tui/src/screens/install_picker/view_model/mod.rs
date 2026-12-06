//! What the install location picker says: the space the game needs, a row per library
//! (its kind, its free space, whether the game fits), and the keys in the title.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::LibraryFolder;
use crate::keymap::{InstallPickerAction, hints, key_of};
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

/// The picker's title and rows.
pub fn build(browser: &Browser) -> Props {
    let estimate = browser.install_estimate;
    let mut lines = Vec::new();
    if let Some(est) = estimate {
        lines.push(vec![
            Seg::new("Needs ", Tone::Dim),
            Seg::new(convert(est as f64), Tone::Value),
            Seg::new(" on disk", Tone::Dim),
        ]);
        lines.push(Vec::new());
    }
    if browser.install_libraries.is_empty() {
        lines.push(vec![Seg::new("No library folders found.", Tone::Dim)]);
    } else {
        for (i, lib) in browser.install_libraries.iter().enumerate() {
            lines.push(row(lib, estimate, i == browser.install_picker_index));
        }
    }
    Props {
        title: format!(
            "Install into which library?  ({})",
            hints(&[
                ("\u{2191}/\u{2193}".to_string(), "choose"),
                (key_of(InstallPickerAction::Install), "install"),
                ("Esc".to_string(), "cancel"),
            ])
        ),
        lines,
    }
}

/// One library: its path and kind, its free space, and a warning when the game
/// (of `estimate` bytes) doesn't fit.
fn row(lib: &LibraryFolder, estimate: Option<u64>, selected: bool) -> Vec<Seg> {
    let fits = match (estimate, lib.free_bytes) {
        (Some(est), Some(free)) => free >= est,
        _ => true,
    };
    let tone = if selected {
        Tone::Selection
    } else {
        Tone::Value
    };
    let mut segs = vec![
        Seg::new(if selected { "▶ " } else { "  " }, tone),
        Seg::new(lib.path.clone(), tone),
        Seg::new(format!("  {}", lib.kind), Tone::Dim),
    ];
    if let Some(free) = lib.free_bytes {
        let info = if fits { Tone::Dim } else { Tone::Warning };
        segs.push(Seg::new(format!("  ({} free)", convert(free as f64)), info));
        if !fits {
            segs.push(Seg::new("  ✗ not enough space", Tone::Warning));
        }
    }
    segs
}
