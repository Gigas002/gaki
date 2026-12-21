use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_are_drawn_under_the_title() {
    let vm = Props {
        title: "Install into which library?".into(),
        lines: vec![vec![
            Seg::new("▶ ", Tone::Selection),
            Seg::new("/mnt", Tone::Selection),
        ]],
    };
    let buf = draw_on(48, 4, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Install into which library?"));
    assert!(row(&buf, 1).starts_with("│▶ /mnt"));
}
