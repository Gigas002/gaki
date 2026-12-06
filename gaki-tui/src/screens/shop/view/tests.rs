use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_and_footer() {
    let vm = Props {
        title: "Steam Store · [Search]".into(),
        rows: vec![vec![Seg::new("Results", Tone::Dim)].into()],
        selected: None,
        footer: vec![vec![Seg::new("keys", Tone::Dim)]],
    };
    let buf = draw_on(30, 6, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Steam Store · [Search]"));
    assert!(row(&buf, 1).starts_with("│Results"));
    assert!(row(&buf, 4).starts_with("│keys"));
}
