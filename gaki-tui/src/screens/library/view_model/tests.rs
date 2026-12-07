use super::*;
use crate::app::game::Game;
use crate::app::steam::LibraryGame;

fn game(app_id: u32, name: &str) -> Game {
    Game::from_library(LibraryGame {
        app_id,
        name: name.into(),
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
    })
}

#[test]
// Without `social` the game list is the only left pane.
#[allow(irrefutable_let_patterns)]
fn the_library_view_lists_the_games_and_details_the_highlighted_one() {
    let browser = Browser::new(vec![game(2, "Beta"), game(1, "Alpha")]);
    let vm = build(&browser, Some("ferris"), 10);
    let Left::Games(list) = &vm.left else {
        panic!("the game list, not {:?}", vm.left);
    };
    let names: Vec<&str> = list.rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Beta"]);
    assert_eq!(list.selected, Some(0));
    let detail::Props::Game(g) = &vm.detail else {
        panic!("the highlighted game, not {:?}", vm.detail);
    };
    assert_eq!(g.name, "Alpha");
    assert_eq!(vm.status, status_bar::props(&browser, Some("ferris")));
}

#[test]
fn an_empty_library_details_no_game() {
    let vm = build(&Browser::new(Vec::new()), None, 10);
    assert_eq!(vm.detail, detail::props(None, false));
}

#[cfg(feature = "social")]
#[test]
fn the_friends_tab_puts_the_friends_panel_on_the_left() {
    let mut browser = Browser::new(vec![game(1, "Alpha")]);
    browser.view = View::Friends;
    let vm = build(&browser, None, 7);
    assert_eq!(
        vm.left,
        Left::Friends(crate::screens::friends::view_model::build(&browser, 7))
    );
    assert!(vm.friends_tab.active);
}
