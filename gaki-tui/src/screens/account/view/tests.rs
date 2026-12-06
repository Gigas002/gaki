use super::*;
use crate::screens::test_support::{draw as draw_on, row};

#[test]
fn labels_and_values_in_two_columns() {
    let vm = AccountVm {
        title: "Account".into(),
        rows: vec![("Login".into(), "ferris".into())],
        empty: String::new(),
    };
    // 50 wide: 48 inside, 28% of it (13) for the labels, one space between.
    let buf = draw_on(50, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│Login         ferris"));
    assert_eq!(buf[(1, 1)].fg, theme::label().fg.unwrap());
    assert_eq!(buf[(15, 1)].fg, theme::value().fg.unwrap());
}

#[test]
fn without_information_it_says_so() {
    let vm = AccountVm {
        title: "Account".into(),
        rows: vec![],
        empty: "No account information".into(),
    };
    let buf = draw_on(50, 3, |f| draw(f, f.area(), &vm));
    assert!(row(&buf, 1).starts_with("│No account"));
}
