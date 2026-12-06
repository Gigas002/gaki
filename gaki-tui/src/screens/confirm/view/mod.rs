//! Draws a yes/no prompt: the question in the design system's confirm dialog.

use gaki_tui_ui::molecules::confirm;
use ratatui::Frame;
use ratatui::layout::Rect;

use crate::ui::theme;

#[cfg(test)]
mod tests;

/// Draw the dialog asking `question` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, question: &str) {
    frame.render_widget(confirm::render(theme::get(), question), area);
}
