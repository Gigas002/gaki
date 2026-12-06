//! Draws the Proton runtimes overlay: a list to pick from in a panel.

use gaki_tui_ui::molecules::pick_list::{self, Props};
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw `vm` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, vm: &Props) {
    frame.render_widget(pick_list::render(theme::get(), vm), area);
}
