use super::*;

#[test]
fn each_piece_takes_its_tones_style() {
    let theme = Theme::default();
    let l = line(
        &theme,
        &[Seg::new("a", Tone::Good), Seg::new("b", Tone::Plain)],
    );
    assert_eq!(l.spans.len(), 2);
    assert_eq!(l.spans[0].style, theme.styles.good);
    assert_eq!(l.spans[1].style, ratatui::style::Style::default());
    assert_eq!(l.spans[1].content, "b");
}
