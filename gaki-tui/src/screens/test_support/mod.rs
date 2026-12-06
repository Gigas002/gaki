//! Helpers for the screens' view tests: draw on the test backend, read rows back.

use ratatui::Frame;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;

/// Draw with `f` on a `w` x `h` test backend; the resulting buffer.
pub fn draw(w: u16, h: u16, f: impl FnOnce(&mut Frame)) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).expect("test backend");
    terminal.draw(f).expect("draw on the test backend");
    terminal.backend().buffer().clone()
}

/// Row `y` of `buf` as text.
pub fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}
