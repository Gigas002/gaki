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

#[test]
fn wrap_breaks_at_words_and_keeps_line_breaks() {
    assert_eq!(wrap("one two three", 7), ["one two", "three"]);
    assert_eq!(wrap("a\nb c", 10), ["a", "b c"]);
    // A word longer than the width overflows its own line.
    assert_eq!(wrap("x abcdefgh y", 4), ["x", "abcdefgh", "y"]);
    assert_eq!(wrap("whole text", 0), ["whole text"]);
    assert_eq!(wrap("", 5), [""]);
}
