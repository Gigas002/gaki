//! Draws the Steam Store overlay: the design system's list over a footer.

use gaki_tui_ui::molecules::list_panel::{self, Props};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &Props) {
    list_panel::draw(frame, area, theme::get(), vm);
}
