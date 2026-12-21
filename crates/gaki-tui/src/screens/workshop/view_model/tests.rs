use super::*;
use crate::app::steam::WorkshopItem;

fn item(title: &str, installed: bool, update: bool) -> WorkshopItem {
    WorkshopItem {
        title: title.into(),
        installed,
        subscribed: true,
        update_available: update,
        ..WorkshopItem::default()
    }
}

#[test]
fn an_empty_status_list_says_how_to_browse() {
    let browser = Browser::new(Vec::new());
    let vm = build(&browser, 20);
    assert_eq!(vm.title, "Workshop (0)");
    assert!(
        vm.lines
            .iter()
            .any(|l| l == &vec![Seg::new("Nothing installed or subscribed.", Tone::Base)])
    );
}

#[test]
fn the_status_list_keeps_the_highlight_in_its_rows() {
    let mut browser = Browser::new(Vec::new());
    browser.workshop = (0..10)
        .map(|i| item(&format!("item {i}"), i % 2 == 0, i == 9))
        .collect();
    browser.workshop_selected = 9;
    // 8 rows: the status line, a blank, the list, a blank and the keys leave 4 for items.
    let vm = build(&browser, 8);
    let titles: Vec<&str> = vm
        .lines
        .iter()
        .filter(|l| l.len() >= 3 && (l[1].text == "● " || l[1].text == "○ "))
        .map(|l| l[2].text.as_str())
        .collect();
    assert_eq!(titles, ["item 6", "item 7", "item 8", "item 9"]);
    assert_eq!(
        vm.lines[0],
        vec![Seg::new("1 update(s) available", Tone::Dim)]
    );
}

#[test]
fn browse_shows_the_query_and_how_to_search() {
    let mut browser = Browser::new(Vec::new());
    browser.workshop_browse = true;
    browser.workshop_query = "maps".into();
    let vm = build(&browser, 20);
    assert!(vm.title.starts_with("Workshop browse — Enter: search"));
    assert_eq!(vm.lines[0][1], Seg::new("maps", Tone::Value));
    assert_eq!(
        vm.lines[3],
        vec![Seg::new(
            "Type a query and press Enter to search the Workshop.",
            Tone::Dim
        )]
    );
}
