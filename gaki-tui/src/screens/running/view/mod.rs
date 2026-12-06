//! Draws the running games overlay: a list in a panel, the highlighted row marked and
//! in the selection style, the others in the "good" style, pids dimmed.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem};

use super::view_model::RunningVm;
use crate::ui::{self, theme};

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &RunningVm) {
    let items: Vec<ListItem<'static>> = if vm.rows.is_empty() {
        ui::empty_list_rows(vm.empty.clone())
    } else {
        vm.rows
            .iter()
            .map(|row| {
                let style = if row.selected {
                    theme::selection()
                } else {
                    theme::good()
                };
                ListItem::new(Line::from(vec![
                    Span::styled(ui::selection_marker(row.selected).to_string(), style),
                    Span::styled(row.name.clone(), style),
                    Span::raw("  ".to_string()),
                    Span::styled(row.pid.clone(), theme::dim()),
                ]))
            })
            .collect()
    };
    let list = List::new(items)
        .block(theme::panel(vm.title.clone()))
        .style(theme::base());
    frame.render_widget(list, area);
}
