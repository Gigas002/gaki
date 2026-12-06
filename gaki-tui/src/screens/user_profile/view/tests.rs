use super::*;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

fn vm(scroll: u16) -> ProfileVm {
    ProfileVm {
        title: "Profile".into(),
        body: (0..3)
            .map(|i| vec![Seg::new(format!("line {i}"), Tone::Value)])
            .collect(),
        footer: vec![vec![Seg::new("keys", Tone::Dim)]],
        scroll,
    }
}

#[test]
fn the_footer_sits_at_the_bottom() {
    let buf = draw_on(20, 8, |f| draw(f, f.area(), &vm(0)));
    assert!(row(&buf, 1).starts_with("│line 0"));
    assert!(row(&buf, 6).starts_with("│keys"));
}

#[test]
fn scrolling_stops_at_the_last_line() {
    let buf = draw_on(20, 8, |f| draw(f, f.area(), &vm(9)));
    assert!(row(&buf, 1).starts_with("│line 2"));
}
