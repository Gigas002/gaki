//! Draws the account overlay: a two-column table of labels and values in a panel.

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::Span;
use ratatui::widgets::{Cell, Row, Table};

use super::view_model::AccountVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &AccountVm) {
    let rows: Vec<Row<'static>> = if vm.rows.is_empty() {
        vec![Row::new(vec![Cell::from(Span::styled(
            vm.empty.clone(),
            theme::value(),
        ))])]
    } else {
        vm.rows
            .iter()
            .map(|(label, value)| {
                Row::new(vec![
                    Cell::from(Span::styled(label.clone(), theme::label())),
                    Cell::from(Span::styled(value.clone(), theme::value())),
                ])
            })
            .collect()
    };
    let table = Table::default()
        .rows(rows)
        .block(theme::panel(vm.title.clone()))
        .style(theme::base())
        .widths([Constraint::Percentage(28), Constraint::Percentage(72)])
        .column_spacing(1);
    frame.render_widget(table, area);
}
