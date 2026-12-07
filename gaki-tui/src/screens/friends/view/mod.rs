//! Draws the Friends panel: its rows in a panel, or its message dimmed.

use gaki_tui_ui::atoms::text::line;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Text};
use ratatui::widgets::Paragraph;

use super::view_model::FriendsVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &FriendsVm) {
    let paragraph = match &vm.empty {
        Some(message) => Paragraph::new(Text::from(message.clone()))
            .block(theme::panel(vm.title.clone()))
            .style(theme::dim()),
        None => {
            let lines: Vec<Line<'static>> = vm
                .lines
                .iter()
                .map(|segs| line(theme::get(), segs))
                .collect();
            Paragraph::new(Text::from(lines))
                .block(theme::panel(vm.title.clone()))
                .style(theme::base())
        }
    };
    frame.render_widget(paragraph, area);
}
