use std::ffi::OsStr;

use super::*;

#[test]
fn colors_need_a_terminal_and_respect_no_color() {
    assert!(wants_color(None, Some(OsStr::new("xterm")), true));
    assert!(wants_color(Some(OsStr::new("")), None, true));
    assert!(!wants_color(None, None, false));
    assert!(!wants_color(Some(OsStr::new("1")), None, true));
    assert!(!wants_color(None, Some(OsStr::new("dumb")), true));
}

#[test]
fn tables_align_on_what_shows() {
    let rows = vec![
        vec!["A".to_owned(), "STATE".to_owned(), "x".to_owned()],
        vec![
            "long".to_owned(),
            paint_if(true, GREEN_BOLD, "ok"),
            "y".to_owned(),
        ],
    ];
    let lines = table(&rows);
    assert_eq!(lines[0], "A     STATE  x");
    assert_eq!(
        lines[1],
        format!("long  {}     y", paint_if(true, GREEN_BOLD, "ok"))
    );
    assert_eq!(visible_len(&lines[1]), lines[0].len());
}

/// Steam text went to the terminal as is: an escape sequence in a name could clear the
/// screen or set the window title. Only colour sequences and line control get through.
#[test]
fn only_colour_and_line_control_reach_the_terminal() {
    let painted = paint_if(true, GREEN_BOLD, "ok");
    assert_eq!(terminal_safe(&painted), painted);
    assert_eq!(terminal_safe("a\tb\r\nc"), "a\tb\r\nc");
    assert_eq!(terminal_safe("x\x1b]0;pwned\x07y"), "x]0;pwnedy");
    assert_eq!(terminal_safe("x\x1b[2Jy"), "x[2Jy");
    assert_eq!(terminal_safe("x\x1b[31;1my"), "x\x1b[31;1my");
    assert_eq!(terminal_safe("x\u{9b}2Jy\u{7f}"), "x2Jy");
    assert_eq!(terminal_safe("x\x1b"), "x");
}
