use super::*;
use crate::app::steam::FriendLookup;

#[test]
fn the_query_with_a_caret() {
    let mut browser = Browser::new(vec![]);
    browser.friend_add_query = "fer".into();
    let vm = build(&browser);
    assert_eq!(vm.lines.len(), 2);
    assert_eq!(
        vm.lines[1],
        vec![Seg::new("fer", Tone::Accent), Seg::new("_", Tone::Cursor)]
    );
}

#[test]
fn the_status_and_who_was_found() {
    let browser = Browser::new(vec![]);
    *browser.friend_add_status.lock().unwrap() = "Sent".into();
    let mut browser = browser;
    browser.friend_search_result = Some(FriendLookup {
        steam_id: 7,
        persona_name: Some("Ferris".into()),
        profile_url: None,
    });
    let vm = build(&browser);
    assert_eq!(vm.lines[3], vec![Seg::new("Sent", Tone::Status)]);
    assert_eq!(vm.lines[5][1], Seg::new("Ferris", Tone::Heading));
    assert_eq!(vm.lines[5][2], Seg::new("  (7)", Tone::Dim));
}
