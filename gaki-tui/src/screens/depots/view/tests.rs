use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_and_footer() {
    let vm = Props {
        title: "Depots (1)".into(),
        rows: vec![
            vec![
                Seg::new("▶ ", Tone::Selection),
                Seg::new("621", Tone::Selection),
            ]
            .into(),
        ],
        selected: Some(0),
        footer: vec![vec![Seg::new("keys", Tone::Dim)]],
    };
    let buf = draw_on(30, 6, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Depots (1)"));
    assert!(row(&buf, 1).starts_with("│▶ 621"));
    assert!(row(&buf, 4).starts_with("│keys"));
}
