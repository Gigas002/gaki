use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::pick_list::Row;
use gaki_tui_ui::tokens::Tone;

#[test]
fn the_title_and_the_marked_row() {
    let vm = Props {
        title: "Title".into(),
        rows: vec![Row {
            selected: true,
            label: Seg::new("One", Tone::Value),
            rest: vec![Seg::new("  x", Tone::Dim)],
        }],
        empty: String::new(),
    };
    let buf = draw_on(20, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Title"));
    assert!(row(&buf, 1).starts_with("│▶ One  x"));
}
