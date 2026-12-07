//! What the cloud overlay says: the keys in the title, the status and the conflicts
//! (with the question or the keys to resolve them) above, and the files.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::CloudResolve;
use crate::keymap::{CloudAction as C, hints, key_of};
use crate::ui::date_time;
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

/// A cloud file's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    /// The file's name.
    pub name: String,
    /// Its size.
    pub size: String,
    /// When it changed (UTC), or empty when unknown.
    pub modified: String,
}

/// The overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudVm {
    /// The panel's title.
    pub title: String,
    /// The lines above the files, wrapped.
    pub header: Vec<Vec<Seg>>,
    /// The files.
    pub files: Vec<FileRow>,
    /// What the table says without files; `None` while they load.
    pub empty: Option<String>,
}

/// The overlay's contents.
pub fn build(browser: &Browser) -> CloudVm {
    let files: Vec<FileRow> = browser
        .cloud_files
        .iter()
        .map(|file| FileRow {
            name: file.filename.clone(),
            size: convert(file.size as f64),
            modified: if file.timestamp > 0 {
                date_time(file.timestamp as u64)
            } else {
                String::new()
            },
        })
        .collect();
    let empty =
        (files.is_empty() && !browser.cloud_state.is_busy()).then(|| "No cloud files.".to_string());
    CloudVm {
        title: format!(
            "Steam Cloud ({})",
            hints(&[
                (key_of(C::Sync), "sync"),
                (key_of(C::Download), "down"),
                (key_of(C::Upload), "up"),
                ("Esc".to_string(), "close"),
            ])
        ),
        header: header_lines(browser),
        files,
        empty,
    }
}

/// The lines above the file table: the status, then the conflicts with the resolve
/// question or its keys.
fn header_lines(browser: &Browser) -> Vec<Vec<Seg>> {
    let state = &browser.cloud_state;
    let mut lines = Vec::new();
    if !browser.cloud_status.is_empty() {
        lines.push(vec![Seg::new(browser.cloud_status.clone(), Tone::Accent)]);
    }
    if state.conflicts.is_empty() {
        return lines;
    }
    lines.push(vec![Seg::new(
        format!(
            "Differ between Steam Cloud and here ({}):",
            state.conflicts.len()
        ),
        Tone::Label,
    )]);
    for c in &state.conflicts {
        lines.push(vec![Seg::new(format!("  {}", c.filename), Tone::Warning)]);
        let local_newer = c.local_timestamp > c.cloud_timestamp;
        let cloud_newer = c.cloud_timestamp > c.local_timestamp;
        lines.push(side("local", c.local_size, c.local_timestamp, local_newer));
        lines.push(side("cloud", c.cloud_size, c.cloud_timestamp, cloud_newer));
    }
    lines.push(match state.confirm {
        Some(CloudResolve::KeepCloud) => vec![Seg::new(
            "Overwrite the local copies with the cloud ones? [y] yes  [n] no",
            Tone::Warning,
        )],
        Some(CloudResolve::KeepLocal) => vec![Seg::new(
            "Overwrite the cloud copies with the local ones? [y] yes  [n] no",
            Tone::Warning,
        )],
        _ if state.sync.is_some() => Vec::new(),
        _ => vec![Seg::new(
            hints(&[
                (key_of(C::KeepCloud), "keep the cloud copies"),
                (key_of(C::KeepLocal), "keep the local copies"),
            ]),
            Tone::Dim,
        )],
    });
    lines
}

/// One side of a conflict: `label  size  time`, plus `newer` when it is.
fn side(label: &str, size: u64, time: u64, newer: bool) -> Vec<Seg> {
    let mark = if newer { "  newer" } else { "" };
    vec![Seg::new(
        format!(
            "    {label}  {:>10}  {} UTC{mark}",
            convert(size as f64),
            date_time(time)
        ),
        if newer { Tone::Good } else { Tone::Dim },
    )]
}
