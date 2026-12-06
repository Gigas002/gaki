use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_are_drawn_under_the_title() {
    let vm = Props {
        title: "Launch options (1)".into(),
        lines: vec![vec![
            Seg::new("Play", Tone::Value),
            Seg::new("  [any]", Tone::Accent),
        ]],
    };
    let buf = draw_on(48, 4, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Launch options (1)"));
    assert!(row(&buf, 1).starts_with("│Play  [any]"));
}
