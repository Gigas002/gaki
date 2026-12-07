use super::*;

#[test]
fn a_wide_glyph_cut_by_the_left_edge_is_blanked() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 6, 1));
    buf.set_string(0, 0, "a界b", ratatui::style::Style::default());
    Cover.render(Rect::new(2, 0, 3, 1), &mut buf);
    assert_eq!(buf[(0, 0)].symbol(), "a");
    assert_eq!(buf[(1, 0)].symbol(), " ", "the glyph's first half");
    assert_eq!(buf[(2, 0)].symbol(), " ", "cleared");
}

#[test]
fn narrow_text_left_of_the_area_stays() {
    let mut buf = Buffer::empty(Rect::new(0, 0, 4, 1));
    buf.set_string(0, 0, "abcd", ratatui::style::Style::default());
    Cover.render(Rect::new(2, 0, 2, 1), &mut buf);
    assert_eq!(buf[(1, 0)].symbol(), "b");
    assert_eq!(buf[(2, 0)].symbol(), " ");
}
