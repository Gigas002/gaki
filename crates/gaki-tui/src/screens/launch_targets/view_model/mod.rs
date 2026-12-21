//! What the "Play as…" overlay says: a row per target (marked, default, what it
//! misses), then the job's status or the keys.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::LaunchTarget;
use crate::keymap::{LaunchTargetsAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's rows.
pub fn build(browser: &Browser) -> Props {
    let mut lines = Vec::new();
    if browser.launch_targets.is_empty() {
        lines.push(vec![Seg::new("No launch targets.", Tone::Dim)]);
    }
    for (i, target) in browser.launch_targets.iter().enumerate() {
        lines.push(row(target, i == browser.launch_targets_index));
    }
    lines.push(Vec::new());
    let status = if !browser.launch_targets_status.is_empty() {
        browser.launch_targets_status.clone()
    } else {
        hints(&[
            (key_of(LaunchTargetsAction::Launch), "launch"),
            ("Esc".to_string(), "close"),
        ])
    };
    lines.push(vec![Seg::new(status, Tone::Dim)]);
    Props {
        title: "Play as…".into(),
        lines,
    }
}

/// One target: marked when highlighted, dimmed when unavailable.
fn row(target: &LaunchTarget, selected: bool) -> Vec<Seg> {
    let tone = if selected {
        Tone::Selection
    } else if target.available {
        Tone::Value
    } else {
        Tone::Dim
    };
    let mut segs = vec![
        Seg::new(selection_marker(selected), tone),
        Seg::new(target.label(), tone),
    ];
    if target.default {
        segs.push(Seg::new("  [default]", Tone::Accent));
    }
    if !target.available {
        let missing = target.missing.as_deref().unwrap_or("unavailable");
        segs.push(Seg::new(format!("  (missing: {missing})"), Tone::Dim));
    }
    segs
}
