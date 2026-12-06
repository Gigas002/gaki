//! Renders the Friends panel and the Chat widget into tui's off-screen
//! `TestBackend` and asserts the optimized behaviour:
//! - Friends: always-visible panel, focus-aware title, whole-list scroll that
//!   keeps the highlight visible.
//! - Chat: newest message anchored at the BOTTOM, own messages RIGHT-aligned,
//!   partner messages LEFT-aligned, with a composer input line.
//!
//! The `*_screenshot` tests dump the rendered buffer as text; run them with
//! `cargo test --test friends_chat -- --nocapture` to eyeball the layout.
#![cfg(feature = "social")]

use gaki_tui::app::browser::{Browser, View};
use gaki_tui::app::game::Game;
use gaki_tui::app::steam::{ChatMessage, Friend, FriendLookup, LibraryGame};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::{Constraint, Direction, Layout, Rect};

/// Point the config and cache at a directory of this test process's own, under
/// `CARGO_TARGET_TMPDIR`: parallel runs of this binary (`scripts/stress.sh`) must not
/// share files. Made once per process, cleared of anything an earlier process with the
/// same PID left; the other tests wait for it.
fn isolate_config() {
    static DIR: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!(
            "{}-{}",
            module_path!(),
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the test config dir");
        libgaki::core::config::set_config_dir(dir.clone());
        // SAFETY: set before any Config::cached() call in this test process.
        #[allow(unsafe_code)]
        unsafe {
            std::env::set_var("XDG_CACHE_HOME", &dir);
        }
        dir
    });
}

fn friend(id: u64, name: &str, state: u32, game: Option<&str>) -> Friend {
    Friend {
        steam_id: id,
        persona_name: Some(name.to_string()),
        persona_state: Some(state),
        game_app_id: None,
        game_name: game.map(|g| g.to_string()),
    }
}

fn msg(text: &str, from_self: bool) -> ChatMessage {
    ChatMessage {
        sender: if from_self { 0 } else { 1 },
        from_self,
        message: text.to_string(),
        timestamp: 0,
    }
}

/// Render `draw` into a `w`x`h` TestBackend and return the buffer as one string
/// per row.
fn render_rows<F: FnOnce(&mut ratatui::Frame)>(w: u16, h: u16, draw: F) -> Vec<String> {
    let backend = TestBackend::new(w, h);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f)).unwrap();
    let buf = terminal.backend().buffer().clone();
    (0..h)
        .map(|y| {
            (0..w)
                .map(|x| buf.cell((x, y)).unwrap().symbol())
                .collect::<String>()
        })
        .collect()
}

fn print_shot(label: &str, rows: &[String]) {
    println!("\n=== {label} ===");
    for r in rows {
        println!("{}", r.trim_end());
    }
}

#[test]
fn friends_panel_focus_aware_and_highlights() {
    isolate_config();
    let mut b = Browser::new(vec![]);
    b.friends = vec![
        friend(1, "Alice", 1, Some("Dota 2")),
        friend(2, "Bob", 0, None),
        friend(3, "Carol", 1, None),
    ];
    b.friends_index = 0;

    // Unfocused: calmer title, no selection background (marker still present).
    b.view = View::Library;
    let unfocused = render_rows(40, 8, |f| {
        {
            let vm = gaki_tui::screens::friends::view_model::build(&b, 6);
            gaki_tui::screens::friends::view::draw(f, Rect::new(0, 0, 40, 8), &vm)
        };
    });
    let joined = unfocused.join("\n");
    assert!(joined.contains("Friends (3)"), "shows friend count");
    assert!(
        joined.contains("[F] focus"),
        "calm title hints how to focus"
    );
    assert!(joined.contains("Alice"), "lists a friend");
    assert!(joined.contains("Dota 2"), "shows the current game");
    print_shot("Friends (unfocused)", &unfocused);

    // Focused: louder title advertising chat + new-window shortcuts.
    b.view = View::Friends;
    let focused = render_rows(40, 8, |f| {
        {
            let vm = gaki_tui::screens::friends::view_model::build(&b, 6);
            gaki_tui::screens::friends::view::draw(f, Rect::new(0, 0, 40, 8), &vm)
        };
    });
    let joined = focused.join("\n");
    assert!(joined.contains("chat"), "focused title advertises chat");
    assert!(
        joined.contains("window"),
        "focused title advertises [t] window"
    );
    assert!(
        joined.contains("\u{25b6}"),
        "highlighted row shows the ▶ marker"
    );
    print_shot("Friends (focused)", &focused);
}

#[test]
fn friends_whole_list_scrolls_to_keep_highlight_visible() {
    isolate_config();
    let mut b = Browser::new(vec![]);
    b.friends = (0..10)
        .map(|i| friend(i as u64, &format!("Friend{i}"), 1, None))
        .collect();
    b.view = View::Friends;

    // Only 3 content rows visible. Highlight the 8th friend: the window must
    // scroll so Friend7 is visible and the early ones are scrolled off.
    b.friends_index = 7;
    let rows = render_rows(30, 5, |f| {
        {
            let vm = gaki_tui::screens::friends::view_model::build(&b, 3);
            gaki_tui::screens::friends::view::draw(f, Rect::new(0, 0, 30, 5), &vm)
        };
    });
    let joined = rows.join("\n");
    assert!(joined.contains("Friend7"), "highlighted friend is visible");
    assert!(
        !joined.contains("Friend0"),
        "early friends scrolled off the top"
    );
    print_shot("Friends (scrolled to #7)", &rows);
}

#[test]
fn chat_bottom_anchored_with_per_side_alignment() {
    isolate_config();
    let mut b = Browser::new(vec![]);
    b.chat_partner = "Alice".to_string();
    b.chat_input = "typing...".to_string();
    b.chat_messages = vec![msg("hello there", false), msg("hi yourself", true)];

    let w = 50u16;
    let h = 14u16;
    let rows = render_rows(w, h, |f| {
        let vm = gaki_tui::screens::chat::view_model::build(&b);
        gaki_tui::screens::chat::view::draw(f, Rect::new(0, 0, w, h), &vm);
    });
    print_shot("Chat", &rows);

    let other_row = rows
        .iter()
        .position(|r| r.contains("hello there"))
        .expect("partner msg");
    let own_row = rows
        .iter()
        .position(|r| r.contains("hi yourself"))
        .expect("own msg");

    // Newest (own) message sits BELOW the earlier partner message.
    assert!(
        own_row > other_row,
        "newest message is anchored lower (bottom)"
    );

    // Partner message LEFT-aligned, own message RIGHT-aligned: the own text must
    // start in a much later column than the partner text.
    let other_col = rows[other_row].find("hello there").unwrap();
    let own_col = rows[own_row].find("hi yourself").unwrap();
    assert!(
        own_col > other_col + 10,
        "own message right-aligned (own col {own_col}) vs partner left (col {other_col})"
    );

    // Both messages hug the bottom: they are in the lower half of the panel.
    assert!(
        other_row >= (h as usize) / 2,
        "messages bottom-anchored, not at top"
    );

    // Composer present: a separator row and the input line with the caret.
    let joined = rows.join("\n");
    assert!(
        joined.contains("typing..."),
        "composer shows the in-progress input"
    );
    assert!(
        joined.contains('\u{2500}'),
        "a separator divides history from input"
    );
    assert!(joined.contains("me:"), "own messages are labelled");
    assert!(joined.contains("Alice:"), "partner messages are labelled");
}

fn game(id: u32, name: &str) -> Game {
    Game::from_library(LibraryGame {
        app_id: id,
        name: name.to_string(),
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

/// A fixed test layout of Detail (top) over a Friends panel (bottom). Proves
/// both widgets render, in order, in one frame.
#[test]
fn right_pane_splits_detail_over_friends() {
    isolate_config();
    let mut b = Browser::new(vec![game(1, "Alpha")]);
    b.friends = vec![friend(1, "Alice", 1, Some("Dota 2"))];

    let w = 60u16;
    let h = 24u16;
    let rows = render_rows(w, h, |f| {
        let right = Rect::new(0, 0, w, h);
        let friends_h = (right.height / 3).clamp(6, 16);
        let split = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(6), Constraint::Length(friends_h)])
            .split(right);
        let selected = b.selected();
        f.render_widget(
            gaki_tui::screens::library::widgets::detail::render(
                &gaki_tui::screens::library::widgets::detail::props(selected.as_ref(), false),
                40,
                split[0].height.saturating_sub(2),
            ),
            split[0],
        );
        let fr_rows = split[1].height.saturating_sub(2) as usize;
        {
            let vm = gaki_tui::screens::friends::view_model::build(&b, fr_rows);
            gaki_tui::screens::friends::view::draw(f, split[1], &vm)
        };
    });
    print_shot("Right pane (detail over friends)", &rows);

    let detail_row = rows
        .iter()
        .position(|r| r.contains("Detail"))
        .expect("detail panel");
    let friends_row = rows
        .iter()
        .position(|r| r.contains("Friends"))
        .expect("friends panel");
    assert!(detail_row < friends_row, "Detail sits above Friends");
    assert!(
        rows.join("\n").contains("Alice"),
        "friend listed in the panel"
    );
}

#[test]
fn friend_add_overlay_shows_input_and_resolved_preview() {
    isolate_config();
    let mut b = Browser::new(vec![]);

    // Typed query, no search yet: the labelled input is shown with a caret.
    b.show_friend_add = true;
    b.friend_add_query = "gabelogannewell".to_string();
    let rows = render_rows(70, 10, |f| {
        {
            let vm = gaki_tui::screens::friend_add::view_model::build(&b);
            gaki_tui::screens::friend_add::view::draw(f, Rect::new(0, 0, 70, 10), &vm)
        };
    });
    let joined = rows.join("\n");
    assert!(joined.contains("Add friend"), "overlay titled");
    assert!(
        joined.contains("vanity"),
        "label names the accepted reference forms"
    );
    assert!(joined.contains("gabelogannewell"), "shows the typed query");
    assert!(
        joined.contains("[Enter] search"),
        "title hints the search key"
    );
    assert!(
        joined.contains("[a] send request"),
        "title hints the add key"
    );
    print_shot("Add friend (input)", &rows);

    // After a successful `friends search`, a resolved-account preview appears.
    b.friend_search_result = Some(FriendLookup {
        steam_id: 76561197960287930,
        persona_name: Some("Rabscuttle".to_string()),
        profile_url: None,
    });
    if let Ok(mut status) = b.friend_add_status.lock() {
        *status = "Found Rabscuttle".to_string();
    }
    let rows = render_rows(70, 12, |f| {
        {
            let vm = gaki_tui::screens::friend_add::view_model::build(&b);
            gaki_tui::screens::friend_add::view::draw(f, Rect::new(0, 0, 70, 12), &vm)
        };
    });
    let joined = rows.join("\n");
    assert!(joined.contains("Resolved:"), "resolved preview present");
    assert!(joined.contains("Rabscuttle"), "preview names the account");
    assert!(
        joined.contains("76561197960287930"),
        "preview shows the SteamID"
    );
    assert!(
        joined.contains("send the friend request"),
        "preview hints the confirm key"
    );
    print_shot("Add friend (resolved)", &rows);
}

#[test]
fn chat_overflow_keeps_newest() {
    isolate_config();
    let mut b = Browser::new(vec![]);
    b.chat_partner = "Alice".to_string();
    // More messages than rows: oldest must be dropped, newest kept.
    b.chat_messages = (0..20)
        .map(|i| msg(&format!("msg{i}"), i % 2 == 0))
        .collect();

    let w = 40u16;
    let h = 10u16; // small: forces overflow
    let rows = render_rows(w, h, |f| {
        let vm = gaki_tui::screens::chat::view_model::build(&b);
        gaki_tui::screens::chat::view::draw(f, Rect::new(0, 0, w, h), &vm);
    });
    let joined = rows.join("\n");
    assert!(joined.contains("msg19"), "newest message kept");
    assert!(!joined.contains("msg0"), "oldest dropped");
    print_shot("Chat (overflow keeps newest)", &rows);
}

#[test]
fn the_profile_overlay_shows_the_user_fields() {
    use gaki_tui::screens::user_profile::ProfileView;
    use libgaki::steam_client::UserProfile;
    let view = ProfileView::with_profile(UserProfile {
        steam_id: 76561197960287930,
        persona_name: Some("Rabscuttle".into()),
        profile_url: "https://steamcommunity.com/id/rabscuttle/".into(),
        visibility: 3,
        real_name: Some("Robin".into()),
        location: Some("Bellevue, WA".into()),
        created: Some(1_000_000_000),
        persona_state: Some(1),
        game_name: Some("Half-Life".into()),
        summary: Some("Hello<br>there".into()),
        ..UserProfile::default()
    });
    let mut terminal = ratatui::Terminal::new(ratatui::backend::TestBackend::new(100, 24)).unwrap();
    terminal
        .draw(|frame| {
            let vm = gaki_tui::screens::user_profile::view_model::build(&view);
            gaki_tui::screens::user_profile::view::draw(frame, frame.area(), &vm)
        })
        .unwrap();
    let buffer = terminal.backend().buffer();
    let screen: String = (0..24)
        .map(|y| {
            (0..100)
                .map(|x| buffer.cell((x, y)).unwrap().symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n");
    assert!(screen.contains("Profile · Rabscuttle"), "{screen}");
    assert!(screen.contains("(76561197960287930)"), "{screen}");
    assert!(
        screen.contains("https://steamcommunity.com/id/rabscuttle/"),
        "{screen}"
    );
    assert!(screen.contains("Bellevue, WA"), "{screen}");
    assert!(screen.contains("2001-09-09"), "{screen}");
    assert!(screen.contains("Half-Life"), "{screen}");
    assert!(screen.contains("Hello"), "{screen}");
    assert!(screen.contains("[E] profile page"), "{screen}");
}

#[test]
fn the_friends_tab_hints_its_own_keys() {
    isolate_config();
    let mut browser = Browser::new(vec![]);
    let footer = |browser: &Browser| -> String {
        let mut terminal = Terminal::new(TestBackend::new(140, 2)).unwrap();
        terminal
            .draw(|f| {
                f.render_widget(
                    gaki_tui::screens::library::widgets::status_bar::render(
                        &gaki_tui::screens::library::widgets::status_bar::props(browser, None),
                    ),
                    f.area(),
                )
            })
            .unwrap();
        let buf = terminal.backend().buffer();
        (0..140).map(|x| buf[(x, 1)].symbol()).collect()
    };
    let library = footer(&browser);
    assert!(library.contains("[f] fav"), "{library}");
    browser.view = View::Friends;
    let friends = footer(&browser);
    assert!(friends.contains("[w] wishlist"), "{friends}");
    assert!(friends.contains("[t] window"), "{friends}");
    assert!(!friends.contains("fav"), "no library keys: {friends}");
}
