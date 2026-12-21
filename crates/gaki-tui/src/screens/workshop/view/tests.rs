use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_are_drawn_under_the_title() {
    let vm = Props {
        title: "Workshop (1)".into(),
        lines: vec![vec![
            Seg::new("> ", Tone::Accent),
            Seg::new("● ", Tone::Good),
            Seg::new("Maps", Tone::Selection),
        ]],
    };
    let buf = draw_on(48, 4, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Workshop (1)"));
    assert!(row(&buf, 1).starts_with("│> ● Maps"));
}
