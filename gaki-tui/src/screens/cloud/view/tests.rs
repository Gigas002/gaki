use super::*;
use crate::screens::cloud::view_model::FileRow;
use crate::screens::test_support::{draw as draw_on, row};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

#[test]
fn the_header_then_a_gap_then_the_table() {
    let vm = CloudVm {
        title: "Steam Cloud".into(),
        header: vec![vec![Seg::new("Synced.", Tone::Accent)]],
        files: vec![FileRow {
            name: "save.dat".into(),
            size: "1 KB".into(),
            modified: String::new(),
        }],
        empty: None,
    };
    let buf = draw_on(40, 8, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│Synced."));
    assert!(row(&buf, 3).starts_with("│NAME"));
    assert!(row(&buf, 4).starts_with("│save.dat"));
}

#[test]
fn no_header_no_gap() {
    let vm = CloudVm {
        title: "Steam Cloud".into(),
        header: vec![],
        files: vec![],
        empty: Some("No cloud files.".into()),
    };
    let buf = draw_on(40, 6, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│NAME"));
    assert!(row(&buf, 2).starts_with("│No cloud files."));
}
