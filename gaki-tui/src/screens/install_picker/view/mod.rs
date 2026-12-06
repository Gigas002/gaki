//! Draws the install location picker from its view model.

use gaki_tui_ui::molecules::text_panel::{self, Props};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &Props) {
    frame.render_widget(text_panel::render(theme::get(), vm), area);
}
