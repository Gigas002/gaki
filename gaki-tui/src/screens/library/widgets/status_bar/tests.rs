use super::*;
use crate::screens::test_support::{draw, row};

fn props() -> Props {
    Props {
        status: vec![Seg::new("6/6 shown", Tone::Value)],
        hints: vec![("[q]".into(), " quit")],
        badge: "gaki-tui v1".into(),
    }
}

#[test]
fn the_status_over_the_hints() {
    let buf = draw(30, 2, |f| f.render_widget(render(&props()), f.area()));
    assert!(row(&buf, 0).starts_with("6/6 shown"));
    assert!(row(&buf, 1).starts_with("[q] quit"));
}

#[test]
fn the_badge_takes_the_bottom_row_then_the_top_then_none() {
    let p = props();
    let area = |w| Rect::new(0, 10, w, 2);
    // "[q] quit" is 8 wide, the badge 11, plus 2: 21.
    assert_eq!(badge_area(area(21), &p).map(|r| r.y), Some(11));
    let wide_hints = Props {
        hints: vec![("[q]".into(), " quit and a very long description")],
        ..props()
    };
    // "6/6 shown" is 9 wide: 22 fits the top row.
    assert_eq!(badge_area(area(22), &wide_hints).map(|r| r.y), Some(10));
    assert_eq!(badge_area(area(21), &wide_hints), None);
}

#[test]
fn the_props_count_the_library() {
    let browser = Browser::new(Vec::new());
    let p = props_of(&browser);
    assert_eq!(p.status[0].text, "0/0 shown");
    assert!(p.badge.starts_with("gaki-tui v"));
    assert!(p.hints.iter().any(|(_, d)| *d == " help  "));
}

fn props_of(browser: &Browser) -> Props {
    super::props(browser, None)
}
