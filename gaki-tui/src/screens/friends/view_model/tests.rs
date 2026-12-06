use super::*;
use crate::app::browser::View;
use crate::app::steam::Friend;

fn friend(name: &str, state: u32, game: Option<&str>) -> Friend {
    Friend {
        steam_id: 1,
        persona_name: Some(name.into()),
        persona_state: Some(state),
        game_app_id: None,
        game_name: game.map(Into::into),
    }
}

#[test]
fn online_friends_are_bright_with_their_game() {
    let mut browser = Browser::new(vec![]);
    browser.friends = vec![friend("A", 1, Some("Portal")), friend("B", 0, None)];
    browser.friends_index = 1;
    let vm = build(&browser, 10);
    assert_eq!(vm.lines[0][1], Seg::new("● ", Tone::Good));
    assert_eq!(vm.lines[0][2], Seg::new("A", Tone::Value));
    assert_eq!(vm.lines[0][3], Seg::new(" — Portal", Tone::Accent));
    // Highlighted but the panel isn't focused: bright, not the selection style.
    assert_eq!(vm.lines[1][0], Seg::new("▶ ", Tone::Accent));
    assert_eq!(vm.lines[1][2], Seg::new("B", Tone::Value));
    assert!(vm.title.starts_with("Friends (2)"));
}

#[test]
fn a_focused_panel_highlights_in_the_selection_style() {
    let mut browser = Browser::new(vec![]);
    browser.friends = vec![friend("A", 0, None)];
    browser.view = View::Friends;
    let vm = build(&browser, 10);
    assert_eq!(vm.lines[0][2], Seg::new("A", Tone::Selection));
    assert!(vm.title.starts_with("● Friends (1)"));
}

#[test]
fn the_list_scrolls_to_keep_the_highlight_in_view() {
    let mut browser = Browser::new(vec![]);
    browser.friends = (0..5).map(|i| friend(&i.to_string(), 1, None)).collect();
    browser.friends_index = 4;
    let vm = build(&browser, 2);
    let names: Vec<&str> = vm.lines.iter().map(|l| l[2].text.as_str()).collect();
    assert_eq!(names, ["3", "4"]);
}

#[test]
fn no_friends_says_whether_they_are_loading() {
    let mut browser = Browser::new(vec![]);
    assert!(build(&browser, 5).empty.unwrap().contains("load friends"));
    browser.friends_loading = true;
    assert_eq!(
        build(&browser, 5).empty.as_deref(),
        Some("Loading friends…")
    );
}
