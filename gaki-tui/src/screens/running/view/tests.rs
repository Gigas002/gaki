use super::*;
use crate::screens::running::view_model::Row;
use crate::screens::test_support::{draw as draw_on, row};

#[test]
fn the_highlighted_row_is_marked_and_styled() {
    let vm = RunningVm {
        title: "Running (x stop)".into(),
        rows: vec![
            Row {
                name: "A".into(),
                pid: "pid 1".into(),
                selected: false,
            },
            Row {
                name: "B".into(),
                pid: "pid 2".into(),
                selected: true,
            },
        ],
        empty: String::new(),
    };
    let buf = draw_on(30, 4, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 0).starts_with("╭Running (x stop)"));
    assert!(row(&buf, 1).starts_with("│  A  pid 1"));
    assert!(row(&buf, 2).starts_with("│▶ B  pid 2"));
    assert_eq!(buf[(3, 2)].fg, theme::selection().fg.unwrap());
    assert_eq!(buf[(3, 1)].fg, theme::good().fg.unwrap());
}

#[test]
fn an_empty_list_says_why() {
    let vm = RunningVm {
        title: "Running".into(),
        rows: vec![],
        empty: "No games running.".into(),
    };
    let buf = draw_on(30, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│No games running."));
}
