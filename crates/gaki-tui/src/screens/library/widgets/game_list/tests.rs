use super::*;

#[test]
fn names_that_fit_are_unchanged() {
    assert_eq!(marquee("Doom", 10, 7), "Doom"); // shorter than the column
    assert_eq!(marquee("Doom", 4, 3), "Doom"); // exactly fills the column
    assert_eq!(marquee("Doom", 0, 1), "Doom"); // degenerate zero budget
}

#[test]
fn overflowing_names_scroll_and_keep_the_column_width() {
    let name = "Counter-Strike"; // 14 chars, wider than the 6-col budget
    let budget = 6;

    let s0 = marquee(name, budget, 0);
    assert_eq!(
        s0.chars().count(),
        budget,
        "window is exactly the column wide"
    );
    assert_eq!(s0, "Counte");

    // Each tick shifts the window one column to the left.
    assert_eq!(marquee(name, budget, 1), "ounter");

    // It loops: after a full period (name + the gap) it returns to the start.
    let period = name.chars().count() + "   •   ".chars().count();
    assert_eq!(marquee(name, budget, period), s0);
}

#[test]
fn clip_cuts_with_an_ellipsis() {
    assert_eq!(clip("Portal", 10), "Portal");
    assert_eq!(clip("Portal 2", 5), "Port…");
    assert_eq!(clip("Portal", 0), "");
}

fn row(glyph: &'static str, note: Option<&str>, name: &str) -> GameRow {
    GameRow {
        badge: Badge {
            glyph,
            tone: Tone::Link,
            note: note.map(str::to_string),
        },
        name: name.into(),
        name_tone: Tone::ItemInstalled,
    }
}

#[test]
fn a_downloading_row_pins_its_percent_to_the_right() {
    use crate::screens::test_support::{draw, row as text};
    let props = Props {
        title: "All (2)".into(),
        rows: vec![
            row("⬇", Some("42%"), "A Very Long Game Name Indeed"),
            row("●", None, "Short"),
        ],
        selected: Some(1),
    };
    // As the library draws it: with the selection's state, which reserves the
    // highlight symbol's columns on every row.
    let mut state = ratatui::widgets::ListState::default().with_selected(Some(1));
    let buf = draw(24, 4, |f| {
        f.render_stateful_widget(render(&props, 24, 0), f.area(), &mut state)
    });
    let first = text(&buf, 1);
    assert!(first.ends_with("42%│"), "{first}");
    assert!(first.contains('…'), "{first}");
    assert!(text(&buf, 0).starts_with("╭All (2)"));
}
