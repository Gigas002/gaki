//! What an overlay is drawn on: the area cleared.

use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::text::Span;
use ratatui::widgets::{Clear, Widget};

#[cfg(test)]
mod tests;

/// [`Clear`], plus a wide character (CJK, emoji) that the area's left edge cuts in
/// half: its first half stays outside, and the terminal would draw the whole glyph over
/// the overlay's border, so it becomes a space.
pub struct Cover;

impl Widget for Cover {
    fn render(self, area: Rect, buf: &mut Buffer) {
        Clear.render(area, buf);
        if area.left() <= buf.area.left() {
            return;
        }
        for y in area.top()..area.bottom() {
            let cell = &mut buf[(area.left() - 1, y)];
            if Span::raw(cell.symbol()).width() > 1 {
                cell.set_symbol(" ");
            }
        }
    }
}
