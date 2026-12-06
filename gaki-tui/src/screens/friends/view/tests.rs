use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_under_the_title() {
    let vm = FriendsVm {
        title: "Friends (1)".into(),
        empty: None,
        lines: vec![vec![
            Seg::new("  ", Tone::Accent),
            Seg::new("● ", Tone::Good),
            Seg::new("A", Tone::Value),
        ]],
    };
    let buf = draw_on(20, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Friends (1)"));
    assert!(row(&buf, 1).starts_with("│  ● A"));
}

#[test]
fn the_message_is_dimmed() {
    let vm = FriendsVm {
        title: "Friends (0)".into(),
        empty: Some("Loading".into()),
        lines: vec![],
    };
    let buf = draw_on(20, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│Loading"));
    assert_eq!(buf[(1, 1)].fg, theme::dim().fg.unwrap());
}
