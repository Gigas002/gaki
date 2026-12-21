//! Draws the Store overlay: the section bar, the body wrapped and scrolled (following
//! the composer's end while it's open), and the footer.

use gaki_tui_ui::atoms::text::{Seg, line};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::view_model::StoreVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

fn lines(rows: &[Vec<Seg>]) -> Vec<Line<'static>> {
    rows.iter().map(|segs| line(theme::get(), segs)).collect()
}

fn body(vm: &StoreVm) -> Paragraph<'static> {
    Paragraph::new(lines(&vm.body))
        .style(theme::base())
        .wrap(Wrap { trim: false })
}

/// Rows the body takes once wrapped at `width`, for clamping the scroll.
pub fn body_height(vm: &StoreVm, width: u16) -> usize {
    body(vm).line_count(width.max(1))
}

/// Draw `vm` into `area`; the body's width, which the state keeps to clamp its scroll.
pub fn draw(frame: &mut Frame, area: Rect, vm: &StoreVm) -> u16 {
    let block = theme::panel(vm.title.clone());
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new("").block(block).style(theme::base()), area);
    let [bar, body_area, footer] = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(2),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(line(theme::get(), &vm.sections)).style(theme::base()),
        bar,
    );
    let paragraph = body(vm);
    let rows = paragraph.line_count(body_area.width.max(1));
    // The composer keeps its cursor (the text's end) in sight.
    let scroll = if vm.composing {
        rows.saturating_sub(usize::from(body_area.height)) as u16
    } else {
        vm.scroll.min(rows.saturating_sub(1) as u16)
    };
    frame.render_widget(paragraph.scroll((scroll, 0)), body_area);
    frame.render_widget(
        Paragraph::new(lines(&vm.footer)).style(theme::base()),
        footer,
    );
    body_area.width
}
