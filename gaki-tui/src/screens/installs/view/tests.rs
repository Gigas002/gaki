use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::list_panel::Item;
use gaki_tui_ui::tokens::Tone;

#[test]
fn a_duplicate_spans_its_lines() {
    let vm = Props {
        title: "Installs".into(),
        rows: vec![Item {
            lines: vec![
                vec![Seg::new("▶ Game", Tone::Selection)],
                vec![Seg::new("    keep   /a", Tone::Good)],
            ],
        }],
        selected: Some(0),
        footer: vec![vec![Seg::new("keys", Tone::Dim)]],
    };
    let buf = draw_on(30, 7, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│▶ Game"));
    assert!(row(&buf, 2).starts_with("│    keep   /a"));
    assert!(row(&buf, 5).starts_with("│keys"));
}
