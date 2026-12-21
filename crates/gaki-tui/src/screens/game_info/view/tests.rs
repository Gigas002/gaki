use super::*;
use crate::screens::test_support::{draw as draw_on, row};

fn field(label: &str, value: &str) -> Vec<Seg> {
    vec![
        Seg::new(format!("{label:<LABEL_WIDTH$}"), Tone::Label),
        Seg::new(value, Tone::Value),
    ]
}

#[test]
fn a_long_field_hangs_under_its_value() {
    let rows = hang(
        &[field("Tags", "one two three four five six")],
        LABEL_WIDTH + 14,
    );
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0][1].text, "one two three");
    assert_eq!(rows[1][0].text, " ".repeat(LABEL_WIDTH));
    assert_eq!(rows[1][1].text, "four five six");
}

#[test]
fn other_lines_and_narrow_widths_stay() {
    let other = vec![vec![Seg::new(
        "a long line of plain words here",
        Tone::Value,
    )]];
    assert_eq!(hang(&other, LABEL_WIDTH + 12), other);
    let long = vec![field("Tags", "one two three four five six")];
    assert_eq!(hang(&long, LABEL_WIDTH + 5), long);
}

#[test]
fn tabs_body_and_footer() {
    let vm = GameInfoVm {
        title: "Game info · X".into(),
        tabs: vec![Seg::new(" Details ", Tone::Selection)],
        body: vec![field("Price", "Free")],
        scroll: 0,
        footer: vec![Vec::new(), vec![Seg::new("keys", Tone::Dim)]],
    };
    let buf = draw_on(40, 8, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Game info · X"));
    assert!(row(&buf, 1).starts_with("│ Details "));
    assert!(row(&buf, 3).starts_with(&format!("│{:<LABEL_WIDTH$}Free", "Price")));
    assert!(row(&buf, 6).starts_with("│keys"));
}
