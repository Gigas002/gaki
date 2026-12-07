//! Draws the help overlay: the entries in two columns fitted to the overlay's width
//! (keys cut to half a column, descriptions cut with `…`), scrolled.

use gaki_tui_ui::atoms::text::{Seg, line};
use gaki_tui_ui::tokens::Tone;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Text};
use ratatui::widgets::Paragraph;

use super::view_model::{Entry, HelpVm};
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Space between the two columns.
const GAP: usize = 2;

/// The column widths for an overlay `width` cells wide (borders included).
struct Columns {
    /// One column: the half of a row an entry gets.
    col: usize,
    /// The key field within a column: indent, the longest key, one space.
    key: usize,
}

impl Columns {
    fn new(width: u16, entries: &[Entry]) -> Self {
        let col = (usize::from(width).saturating_sub(2 + GAP) / 2).max(1);
        let longest = entries
            .iter()
            .filter_map(|e| e.keys())
            .map(|k| k.chars().count())
            .max()
            .unwrap_or(0);
        // The keys get at most half a column; a longer one is cut too.
        let key = (2 + longest + 1).min(col / 2);
        Self { col, key }
    }
}

/// `text` padded or cut to exactly `width` characters; a cut ends in `…`.
fn fit(text: &str, width: usize) -> String {
    if text.chars().count() <= width {
        format!("{text:<width$}")
    } else {
        let mut cut: String = text.chars().take(width.saturating_sub(1)).collect();
        if width > 0 {
            cut.push('\u{2026}');
        }
        cut
    }
}

/// Render a single entry into the pieces for one half of a row.
fn entry_segs(entry: &Entry, columns: &Columns) -> Vec<Seg> {
    match entry {
        Entry::Header(title) => vec![Seg::new(fit(title, columns.col), Tone::Heading)],
        Entry::Keys(_, desc) | Entry::Binding(_, desc) => {
            let keys = entry.keys().unwrap_or_default();
            // Indent, then the keys; the last character of the field is
            // always a space, so a long key never runs into its description.
            let keys_field = format!("  {} ", fit(&keys, columns.key.saturating_sub(3)));
            vec![
                Seg::new(keys_field, Tone::Key),
                Seg::new(
                    fit(desc, columns.col.saturating_sub(columns.key)),
                    Tone::Value,
                ),
            ]
        }
        Entry::Blank => vec![Seg::new(" ".repeat(columns.col), Tone::Plain)],
    }
}

/// Draw `vm` into `area`, its columns fitted to the area's width.
pub fn draw(frame: &mut Frame, area: Rect, vm: &HelpVm) {
    let columns = Columns::new(area.width, &vm.entries);
    // Split the entries into two roughly equal halves shown side by side.
    let half = vm.entries.len().div_ceil(2);
    let (left, right) = vm.entries.split_at(half);
    let mut lines: Vec<Line<'static>> = Vec::with_capacity(half);
    for (row, entry) in left.iter().enumerate() {
        let mut segs = entry_segs(entry, &columns);
        segs.push(Seg::new(" ".repeat(GAP), Tone::Plain));
        if let Some(entry) = right.get(row) {
            segs.extend(entry_segs(entry, &columns));
        }
        lines.push(line(theme::get(), &segs));
    }
    let paragraph = Paragraph::new(Text::from(lines))
        .block(theme::panel(vm.title.clone()))
        .style(theme::base())
        .alignment(Alignment::Left)
        .scroll((vm.scroll, 0));
    frame.render_widget(paragraph, area);
}
