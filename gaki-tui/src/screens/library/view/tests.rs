use super::*;
use crate::app::browser::Browser;
use crate::screens::library::view_model;
use crate::screens::test_support::{draw as draw_to, row};

#[test]
fn the_layout_puts_the_tabs_body_and_status_bar_in_order() {
    let a = layout(Rect::new(0, 0, 80, 24));
    assert_eq!((a.tabs.y, a.tabs.height), (0, 3));
    assert_eq!((a.left.y, a.left.height), (3, 19));
    assert_eq!((a.left.width, a.detail.x, a.detail.width), (32, 32, 48));
    assert_eq!((a.status.y, a.status.height), (22, 2));
    assert_eq!(friends_rows(&a), 17);
    if cfg!(feature = "social") {
        assert_eq!((a.friends_tab.x, a.friends_tab.width), (61, 19));
        assert_eq!(a.tabs.width, 61);
    } else {
        assert_eq!(a.tabs.width, 80);
    }
}

#[test]
fn an_empty_library_draws_its_panes() {
    let browser = Browser::new(Vec::new());
    let vm = view_model::build(&browser, None, 10);
    let mut list = ListState::default();
    let buf = draw_to(80, 24, |f| {
        let areas = layout(f.area());
        draw(f, &areas, &vm, &mut list, Art::default(), 0);
    });
    assert!(row(&buf, 0).starts_with("╭Library"));
    assert!(row(&buf, 3).starts_with("╭All (0)"));
    assert!(row(&buf, 3).contains("╭Detail"));
    // The empty state sits in the label column (an audit item: it is cut to 13
    // columns).
    assert!(row(&buf, 20).contains("No game"), "{}", row(&buf, 20));
}
