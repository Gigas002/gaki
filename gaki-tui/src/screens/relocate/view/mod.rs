//! Draws a relocate prompt: the design system's one-line entry.

use gaki_tui_ui::molecules::prompt::{self, Props};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &Props) {
    frame.render_widget(prompt::render(theme::get(), vm), area);
}
