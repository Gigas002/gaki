use super::*;
use crate::screens::settings::view_model::EditorField;
use crate::screens::test_support::{draw as draw_on, row};

fn rows(n: usize) -> Vec<Vec<Seg>> {
    (0..n)
        .map(|i| vec![Seg::new(format!("r{i}"), Tone::Value)])
        .collect()
}

#[test]
fn the_window_keeps_the_selection_in_view() {
    let all = rows(10);
    assert_eq!(window(&all, 0, 3), &all[0..3]);
    assert_eq!(window(&all, 7, 3), &all[5..8]);
    assert_eq!(window(&all, 9, 0), &all[9..10]);
    assert_eq!(window(&all, 0, 20), &all[..]);
}

#[test]
fn a_long_editor_value_wraps_under_the_value_column() {
    let editor = Editor {
        head: Vec::new(),
        fields: vec![EditorField {
            marker: Seg::new("▶ ", Tone::Selection),
            label: Seg::new(format!("{:<15}", "Args"), Tone::Selection),
            value: Seg::new("one two three four", Tone::Value),
        }],
        issues: Vec::new(),
    };
    let out = editor_rows(&editor, 17 + 9);
    // 9 columns of room: "one two", "three", "four".
    assert_eq!(out.len(), 3);
    assert_eq!(out[0][2].text, "one two");
    assert_eq!(out[1][0].text, " ".repeat(17));
    assert_eq!(out[1][1].text, "three");
    assert_eq!(out[2][1].text, "four");
}

#[test]
fn the_settings_tab_draws_its_rows_over_the_footer() {
    let vm = SettingsVm {
        tabs: vec![Seg::new(" Settings ", Tone::Selection)],
        body: Body::Settings {
            rows: rows(3),
            selected: 0,
            footer: vec![vec![Seg::new("keys", Tone::Dim)]],
        },
    };
    let buf = draw_on(30, 10, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Settings"));
    assert!(row(&buf, 1).starts_with("│ Settings "));
    assert!(row(&buf, 3).starts_with("│r0"));
    assert!(row(&buf, 8).starts_with("│keys"));
}
