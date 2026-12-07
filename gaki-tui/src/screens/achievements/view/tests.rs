use super::*;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn rows_are_drawn_in_their_tones_under_the_title() {
    let vm = Props {
        title: "Achievements (1 unlocked / 1)".into(),
        lines: vec![vec![
            Seg::new("✓ ", Tone::Good),
            Seg::new("Won", Tone::Value),
        ]],
    };
    let buf = crate::screens::test_support::draw(40, 3, |f| draw(f, f.area(), &vm));
    assert!(
        crate::screens::test_support::row(&buf, 0).starts_with("╭Achievements (1 unlocked / 1)")
    );
    assert!(crate::screens::test_support::row(&buf, 1).starts_with("│✓ Won"));
    assert_eq!(buf[(1, 1)].fg, theme::good().fg.unwrap());
}
