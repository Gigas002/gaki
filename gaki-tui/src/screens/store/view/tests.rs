use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::tokens::Tone;

fn vm(body: usize, scroll: u16, composing: bool) -> StoreVm {
    StoreVm {
        title: "Store · X".into(),
        sections: vec![Seg::new(" Price ", Tone::Selection)],
        body: (0..body)
            .map(|i| vec![Seg::new(format!("b{i}"), Tone::Value)])
            .collect(),
        footer: vec![vec![], vec![Seg::new("keys", Tone::Dim)]],
        scroll,
        composing,
    }
}

#[test]
fn bar_body_and_footer_and_the_body_width() {
    let mut width = 0;
    let buf = draw_on(30, 10, |f| width = draw(f, f.area(), &vm(3, 0, false)));
    assert_eq!(width, 28);
    assert!(row(&buf, 1).starts_with("│ Price "));
    assert!(row(&buf, 3).starts_with("│b0"));
    assert!(row(&buf, 8).starts_with("│keys"));
}

#[test]
fn the_scroll_stops_at_the_last_line_and_the_composer_follows_its_end() {
    // 10 rows: 8 inside, 2 bar, 2 footer, 4 for the body.
    let buf = draw_on(30, 10, |f| {
        draw(f, f.area(), &vm(6, 99, false));
    });
    assert!(row(&buf, 3).starts_with("│b5"));
    let buf = draw_on(30, 10, |f| {
        draw(f, f.area(), &vm(6, 0, true));
    });
    assert!(row(&buf, 3).starts_with("│b2"));
    assert!(row(&buf, 6).starts_with("│b5"));
}

#[test]
fn the_height_counts_wrapped_rows() {
    let mut v = vm(1, 0, false);
    v.body = vec![vec![Seg::new("x".repeat(25), Tone::Value)]];
    assert_eq!(body_height(&v, 10), 3);
}
