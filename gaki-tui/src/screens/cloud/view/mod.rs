//! Draws the cloud overlay: the header wrapped above (at most half the height), a gap,
//! and the file table.

use gaki_tui_ui::atoms::text::line;
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Cell, Paragraph, Row, Table, Wrap};

use super::view_model::CloudVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &CloudVm) {
    let block = theme::panel(vm.title.clone());
    let inner = block.inner(area);
    frame.render_widget(Paragraph::new("").block(block).style(theme::base()), area);
    let lines: Vec<Line<'static>> = vm.header.iter().map(|s| line(theme::get(), s)).collect();
    let header = Paragraph::new(lines)
        .style(theme::base())
        .wrap(Wrap { trim: false });
    let height = (header.line_count(inner.width.max(1)) as u16).min(inner.height / 2 + 1);
    let [top, _, bottom] = Layout::vertical([
        Constraint::Length(height),
        Constraint::Length(u16::from(height > 0)),
        Constraint::Min(1),
    ])
    .areas(inner);
    frame.render_widget(header, top);
    frame.render_widget(files(vm), bottom);
}

fn files(vm: &CloudVm) -> Table<'static> {
    let mut rows: Vec<Row<'static>> = Vec::new();
    if let Some(empty) = &vm.empty {
        rows.push(Row::new(vec![Cell::from(Span::styled(
            empty.clone(),
            theme::dim(),
        ))]));
    }
    for file in &vm.files {
        rows.push(Row::new(vec![
            Cell::from(Span::styled(file.name.clone(), theme::value())),
            Cell::from(Span::styled(file.size.clone(), theme::dim())),
            Cell::from(Span::styled(file.modified.clone(), theme::dim())),
        ]));
    }
    Table::default()
        .rows(rows)
        .header(Row::new(vec![
            Cell::from(Span::styled("NAME", theme::label())),
            Cell::from(Span::styled("SIZE", theme::label())),
            Cell::from(Span::styled("MODIFIED (UTC)", theme::label())),
        ]))
        .style(theme::base())
        .widths([
            Constraint::Percentage(55),
            Constraint::Percentage(15),
            Constraint::Percentage(30),
        ])
}
