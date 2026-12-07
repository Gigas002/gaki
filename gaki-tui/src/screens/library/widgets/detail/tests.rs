use super::*;
use crate::screens::test_support::{draw, row};

fn game_props(description: Option<&str>) -> Props {
    Props::Game(GameProps {
        id: "620".into(),
        name: "Portal 2".into(),
        groups: vec![vec![("Developer", "Valve".into())]],
        description: description.map(|text| Description {
            text: text.into(),
            expanded: false,
            hint: Some("[i] expand".into()),
        }),
    })
}

#[test]
fn the_content_is_bottom_aligned() {
    let p = game_props(None);
    // Head, values, blank, one field.
    assert_eq!(content_height(&p, 20), 4);
    let buf = draw(36, 8, |f| f.render_widget(render(&p, 20, 6), f.area()));
    assert!(row(&buf, 0).starts_with("╭Detail"));
    let rows: Vec<String> = (0..8).map(|y| row(&buf, y)).collect();
    assert!(rows[3].starts_with("│ID            Name"), "{rows:#?}");
    assert!(rows[6].starts_with("│Developer     Valve"));
}

#[test]
fn a_long_description_is_capped_with_an_ellipsis_and_shows_its_key() {
    let text = (0..20)
        .map(|i| format!("w{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let p = game_props(Some(&text));
    let buf = draw(30, 20, |f| f.render_widget(render(&p, 8, 18), f.area()));
    let rows: Vec<String> = (0..20).map(|y| row(&buf, y)).collect();
    let hint = rows
        .iter()
        .position(|r| r.contains("[i] expand"))
        .expect("the hint");
    assert!(rows[hint - 1].contains("Description"));
    // Six lines, the last cut with an ellipsis.
    assert!(rows[hint - 1 + 5].contains('…'), "{rows:#?}");
}

#[test]
fn no_game_says_so() {
    let p = props(None, false);
    assert_eq!(p, Props::Empty("No game selected".into()));
    assert_eq!(content_height(&p, 20), 1);
}

/// The empty state spans the label and value columns: it used to sit in the 13-column
/// label column alone, which cut it short.
#[test]
fn no_game_is_said_in_full() {
    let p = Props::Empty("No game selected".into());
    let buf = draw(40, 5, |f| f.render_widget(render(&p, 38, 3), f.area()));
    let rows: Vec<String> = (0..5).map(|y| row(&buf, y)).collect();
    assert!(
        rows.iter().any(|r| r.contains("No game selected")),
        "{rows:#?}"
    );
}
