//! Draws the wallet overlay: its lines centred in a panel.

use gaki_tui_ui::atoms::text::line;
use ratatui::Frame;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Text};
use ratatui::widgets::Paragraph;

use super::view_model::WalletVm;
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &WalletVm) {
    let lines: Vec<Line<'static>> = vm
        .lines
        .iter()
        .map(|seg| line(theme::get(), std::slice::from_ref(seg)))
        .collect();
    let paragraph = Paragraph::new(Text::from(lines))
        .block(theme::panel(vm.title.clone()))
        .style(theme::base())
        .alignment(Alignment::Center);
    frame.render_widget(paragraph, area);
}
