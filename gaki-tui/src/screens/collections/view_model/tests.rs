use super::*;
use crate::app::steam::Collection;

fn collection(name: &str, count: Option<u64>, app_ids: Vec<u32>, dynamic: bool) -> Collection {
    Collection {
        name: name.into(),
        count,
        app_ids,
        dynamic,
        ..Default::default()
    }
}

#[test]
fn rows_count_games_and_mark_dynamic_ones() {
    let mut browser = Browser::new(vec![]);
    browser.collections = vec![
        collection("Fav", Some(12), vec![], false),
        collection("Co-op", None, vec![1, 2, 3], true),
    ];
    let vm = build(&browser);
    assert_eq!(vm.lines[0][1], Seg::new("Fav", Tone::Selection));
    assert_eq!(vm.lines[0][3], Seg::new("12 games", Tone::Dim));
    assert_eq!(vm.lines[1][3], Seg::new("3 games · dynamic", Tone::Dim));
    assert!(vm.lines[2].is_empty());
    assert!(vm.lines[3][0].text.contains("add game"));
}

#[test]
fn the_name_prompt_says_whether_it_creates_or_renames() {
    let mut browser = Browser::new(vec![]);
    browser.collections_input = Some("Co".into());
    let vm = build(&browser);
    assert_eq!(
        vm.lines[0][0],
        Seg::new("New collection name: ", Tone::Label)
    );
    assert_eq!(vm.lines[0][1], Seg::new("Co", Tone::Accent));
    assert_eq!(
        vm.lines[2],
        vec![Seg::new("Enter to create · Esc to cancel", Tone::Dim)]
    );
    browser.collections_renaming = Some("Old".into());
    browser.collections_status = "Taken".into();
    let vm = build(&browser);
    assert_eq!(vm.lines[0][0].text, "Rename \"Old\" to: ");
    assert_eq!(vm.lines[2], vec![Seg::new("Taken", Tone::Warning)]);
}

#[test]
fn deleting_asks_first() {
    let mut browser = Browser::new(vec![]);
    browser.collections = vec![collection("Fav", Some(1), vec![], false)];
    browser.collections_delete = Some("Fav".into());
    let vm = build(&browser);
    assert_eq!(
        vm.lines[2][0].text,
        "Delete the collection \"Fav\"? Its games stay in your library."
    );
    assert_eq!(vm.lines[3], vec![Seg::new("[y] yes  [n] no", Tone::Dim)]);
}

#[test]
fn none_says_how_to_create_one() {
    let vm = build(&Browser::new(vec![]));
    let new = key_of(C::New);
    assert_eq!(
        vm.lines[0][0].text,
        format!("No collections. [{new}] to create one.")
    );
}
