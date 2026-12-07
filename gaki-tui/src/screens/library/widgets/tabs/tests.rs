use super::*;
use crate::screens::test_support::{draw, row};

fn props(active: bool) -> Props {
    Props {
        title: "Library".into(),
        labels: vec!["All".into(), "Installed".into()],
        selected: 1,
        active,
    }
}

#[test]
fn the_tabs_sit_in_their_box_between_dividers() {
    let buf = draw(30, 3, |f| f.render_widget(render(&props(true)), f.area()));
    assert!(row(&buf, 0).starts_with("╭Library"));
    assert!(
        row(&buf, 1).starts_with("│ All │ Installed "),
        "{:?}",
        row(&buf, 1)
    );
}

#[test]
fn only_an_active_section_highlights_its_tab() {
    let active = draw(30, 3, |f| f.render_widget(render(&props(true)), f.area()));
    let inactive = draw(30, 3, |f| f.render_widget(render(&props(false)), f.area()));
    // "All" starts at column 2, "Installed" (the selected tab) at 8.
    assert_eq!(active[(8, 1)].symbol(), "I");
    assert_ne!(active[(8, 1)].style(), active[(2, 1)].style());
    assert_eq!(inactive[(8, 1)].style(), inactive[(2, 1)].style());
}

#[test]
fn the_library_props_follow_the_filter_and_the_view() {
    let browser = Browser::new(Vec::new());
    let p = library(&browser);
    assert_eq!(p.labels.len(), Filter::TABS.len());
    assert_eq!(p.selected, browser.filter.index());
    assert_eq!(p.active, browser.view == View::Library);
}
