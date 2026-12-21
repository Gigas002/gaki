use super::*;

#[test]
fn rows_line_up_with_or_without_the_marker() {
    assert_eq!(selection_marker(true), "▶ ");
    assert_eq!(selection_marker(false), "  ");
}
