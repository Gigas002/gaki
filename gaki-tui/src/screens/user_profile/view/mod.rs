//! Draws the profile overlay: the panel, the body wrapped and scrolled (no further than
//! its last line), and the footer at the bottom.

use gaki_tui_ui::atoms::text::line;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{Paragraph, Wrap};

use super::view_model::ProfileVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

fn lines(rows: &[Vec<gaki_tui_ui::atoms::text::Seg>]) -> Vec<Line<'static>> {
    rows.iter().map(|segs| line(theme::get(), segs)).collect()
}

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &ProfileVm) {
    let block = theme::panel(vm.title.clone());
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new("").block(block).style(theme::base()), area);
    let [body, _, bottom] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(vm.footer.len() as u16),
    ])
    .areas(inner);
    frame.render_widget(
        Paragraph::new(lines(&vm.footer)).style(theme::base()),
        bottom,
    );
    let paragraph = Paragraph::new(lines(&vm.body))
        .style(theme::base())
        .wrap(Wrap { trim: false });
    let max = paragraph.line_count(body.width.max(1)).saturating_sub(1);
    frame.render_widget(paragraph.scroll((vm.scroll.min(max as u16), 0)), body);
}
