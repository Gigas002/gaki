use super::*;
use crate::app::game::Game;
use crate::app::steam::LibraryGame;

fn browser_with_game() -> Browser {
    let mut browser = Browser::new(vec![Game::from_library(LibraryGame {
        app_id: 1,
        name: "Alpha".into(),
        is_installed: true,
        install_path: None,
        update_available: false,
        is_owned: true,
        is_family_shared: false,
        platform: None,
        active_branch: None,
        assets: None,
        store_url: None,
        playtime_minutes: None,
        playtime_2weeks_minutes: None,
        last_played: None,
        size_on_disk: None,
    })]);
    browser.open_actions();
    browser
}

#[test]
fn the_title_names_the_game_and_the_first_row_is_highlighted() {
    let browser = browser_with_game();
    let vm = build(&browser);
    assert_eq!(vm.title, "Actions — Alpha");
    assert!(vm.lines[0][0].text.starts_with("type to filter"));
    assert!(vm.lines[1].is_empty());
    assert_eq!(vm.lines[2][0].tone, Tone::Title, "a category heading");
    assert_eq!(vm.lines[3][0], Seg::new("▶ ", Tone::Selection));
}

#[test]
fn a_filter_shows_itself_and_no_match_says_so() {
    let mut browser = browser_with_game();
    for c in "zzzz".chars() {
        browser.actions_filter_push(c);
    }
    let vm = build(&browser);
    assert_eq!(vm.lines[0], vec![Seg::new("filter: zzzz", Tone::Dim)]);
    assert_eq!(
        vm.lines[2],
        vec![Seg::new("No matching actions.", Tone::Dim)]
    );
}

#[test]
fn without_a_game_the_title_is_plain() {
    assert_eq!(build(&Browser::new(vec![])).title, "Actions");
}
