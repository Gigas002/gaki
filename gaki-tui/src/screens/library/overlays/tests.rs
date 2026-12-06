use super::*;
use crate::screens::test_support::{draw as draw_to, row};

#[test]
fn nothing_open_draws_nothing() {
    let browser = Browser::new(Vec::new());
    let buf = draw_to(40, 10, |f| draw(f, &browser));
    assert!((0..10).all(|y| row(&buf, y).trim().is_empty()));
}

#[test]
fn an_open_overlay_is_drawn_centred_over_a_cover() {
    let mut browser = Browser::new(Vec::new());
    browser.show_help = true;
    let buf = draw_to(80, 24, |f| {
        f.render_widget(
            ratatui::widgets::Paragraph::new("x".repeat(80 * 24))
                .wrap(ratatui::widgets::Wrap { trim: false }),
            f.area(),
        );
        draw(f, &browser);
    });
    // `centered_rect(90, 84)` of 80x24: 72 columns from x 4, 20 rows from y 2.
    assert!(row(&buf, 2)[4..].starts_with("╭Help"), "{}", row(&buf, 2));
    assert!(row(&buf, 1).chars().all(|c| c == 'x'));
    assert!(row(&buf, 5).starts_with("xxxx│"), "{}", row(&buf, 5));
}
