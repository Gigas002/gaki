//! Exercises the per-game Actions menu model (applicability + filtering) and
//! renders the new 0.1.16/0.1.17 overlays (actions, versions, game settings,
//! collections, runtime plugins) into tui's off-screen `TestBackend` to prove
//! they lay out and paint without panicking. State is set through the public
//! fields directly so the tests never reach Steam.

use gaki_tui::app::browser::{Action, Browser, Link};
use gaki_tui::app::game::Game;
#[cfg(feature = "collections")]
use gaki_tui::app::steam::Collection;
#[cfg(feature = "versioning")]
use gaki_tui::app::steam::{DepotManifestInfo, PinState};
use gaki_tui::app::steam::{GameSettings, LaunchTarget, LibraryGame};
use gaki_tui::screens::settings::{CleanTab, Pending, SPECS, SettingsView, Tab};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::layout::Rect;
#[cfg(feature = "versioning")]
use std::collections::BTreeMap;

/// Point the config and caches at a directory of this test process's own, under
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
        // The TUI's cache follows it (`utils::paths::cache_directory`).
        gaki_core::core::config::set_config_dir(dir.clone());
        dir
    });
}

fn game(id: u32, name: &str, installed: bool) -> Game {
    Game::from_library(LibraryGame {
        app_id: id,
        name: name.to_string(),
        is_installed: installed,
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

/// Flatten a rendered `TestBackend` buffer into one string for assertions.
fn render<F: FnOnce(&mut ratatui::Frame)>(w: u16, h: u16, draw: F) -> String {
    let backend = TestBackend::new(w, h);
    let mut terminal = Terminal::new(backend).unwrap();
    terminal.draw(|f| draw(f)).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}

#[cfg(all(feature = "versioning", feature = "collections"))]
#[test]
fn action_candidates_depend_on_install_state() {
    isolate_config();

    // An installed game offers Play/Update/Verify/Uninstall, not Install.
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    let actions: Vec<Action> = browser
        .action_candidates()
        .iter()
        .map(|r| r.action)
        .collect();
    assert!(actions.contains(&Action::Play), "installed game can Play");
    assert!(
        actions.contains(&Action::Update),
        "installed game can Update"
    );
    assert!(
        actions.contains(&Action::Uninstall),
        "installed game can Uninstall"
    );
    assert!(actions.contains(&Action::Move), "installed game can Move");
    assert!(
        !actions.contains(&Action::Install),
        "installed game hides Install"
    );

    // Every game offers the new feature actions regardless of install state.
    assert!(
        actions.contains(&Action::Versions),
        "Versions & pinning listed"
    );
    assert!(actions.contains(&Action::Collections), "Collections listed");
    assert!(
        actions.contains(&Action::GameSettings),
        "Game settings listed"
    );

    // A not-installed game offers Install, not Play/Uninstall/Move.
    browser = Browser::new(vec![game(2, "Beta", false)]);
    let actions: Vec<Action> = browser
        .action_candidates()
        .iter()
        .map(|r| r.action)
        .collect();
    assert!(
        actions.contains(&Action::Install),
        "uninstalled game can Install"
    );
    assert!(
        !actions.contains(&Action::Play),
        "uninstalled game hides Play"
    );
    assert!(
        !actions.contains(&Action::Uninstall),
        "uninstalled game hides Uninstall"
    );
    assert!(
        !actions.contains(&Action::Move),
        "uninstalled game hides Move"
    );
}

#[test]
fn actions_filter_narrows_and_selection_tracks() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.open_actions();
    let full = browser.filtered_actions().len();
    assert!(full > 5, "menu lists many actions when unfiltered");

    // Typing narrows to the matching rows and resets the highlight.
    // (Favourite is in every build.)
    for c in "favour".chars() {
        browser.actions_filter_push(c);
    }
    let filtered = browser.filtered_actions();
    assert_eq!(filtered.len(), 1, "only Favourite matches 'favour'");
    assert_eq!(filtered[0].action, Action::Favourite);
    assert_eq!(browser.selected_action(), Some(Action::Favourite));

    browser.actions_filter_pop();
    assert!(
        !browser.filtered_actions().is_empty(),
        "backspacing the filter re-widens the list"
    );
}

#[cfg(feature = "versioning")]
#[test]
fn actions_menu_renders_categories() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.open_actions();
    let text = render(70, 30, |f| {
        let vm = gaki_tui::screens::actions::view_model::build(&browser);
        gaki_tui::screens::actions::view::draw(f, Rect::new(0, 0, 70, 30), &vm);
    });
    assert!(text.contains("Actions"), "menu title renders");
    assert!(text.contains("Alpha"), "menu title names the game");
    assert!(text.contains("Versions"), "a category header renders");
    assert!(
        text.contains("pinning"),
        "the versions/pinning action label renders"
    );
}

#[cfg(feature = "versioning")]
#[test]
fn versions_overlay_renders_pin_and_manifest() {
    isolate_config();
    let mut browser = Browser::new(vec![game(730, "CS", true)]);
    browser.show_versions = true;
    browser.versions_manifests = vec![DepotManifestInfo {
        depot_id: 731,
        depot_name: Some("CS content".to_string()),
        branch: "public".to_string(),
        manifest_id: 12345,
        size: 1024,
    }];
    let mut pinned = BTreeMap::new();
    pinned.insert("731".to_string(), 12345u64);
    browser.versions_available = Some(PinState {
        app_id: 730,
        available: true,
        install_path: Some("C:/games/cs".to_string()),
        pinned: true,
        pinned_manifests: pinned,
    });
    let text = render(80, 20, |f| {
        {
            let vm = gaki_tui::screens::versions::view_model::build(&browser);
            gaki_tui::screens::versions::view::draw(f, Rect::new(0, 0, 80, 20), &vm)
        };
    });
    assert!(text.contains("PINNED"), "pinned banner renders");
    assert!(text.contains("12345"), "the depot manifest id renders");
    assert!(text.contains("731"), "the depot id renders");
}

#[test]
fn game_settings_overlay_renders_rows() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.show_game_config = true;
    browser.game_config = Some(GameSettings {
        app_id: 1,
        profile: None,
        platform: Some("windows".to_string()),
        steam: None,
        effective_profile: Some("proton".to_string()),
        effective_steam: "host".to_string(),
        wrappers: vec!["gamemoderun".to_string(), "mangohud".to_string()],
        game_wrappers: vec!["mangohud".to_string()],
        profiles: vec!["proton".to_string()],
        args: vec!["-dx11".to_string(), "My Save".to_string()],
        env: [("DXVK_HUD".to_string(), "fps".to_string())].into(),
        effective_env: [
            ("DXVK_HUD".to_string(), "fps".to_string()),
            ("PROTON_LOG".to_string(), "1".to_string()),
        ]
        .into(),
        shader_cache: None,
        effective_shader_cache: Some("/cache/shaders".into()),
    });
    let text = render(70, 16, |f| {
        {
            let vm = gaki_tui::screens::game_config::view_model::build(&browser);
            gaki_tui::screens::game_config::view::draw(f, Rect::new(0, 0, 70, 16), &vm)
        };
    });
    assert!(
        text.contains("Profile: (default: proton)"),
        "an unset profile shows the default"
    );
    assert!(text.contains("Platform: windows"), "platform renders");
    assert!(
        text.contains("Steam: (profile: host)"),
        "an unset Steam integration shows the profile's"
    );
    assert!(
        text.contains(r#"Args: -dx11 "My Save""#),
        "arguments render, quoted where needed"
    );
    assert!(
        text.contains("Env: DXVK_HUD=fps"),
        "the game's own variables render"
    );
    assert!(
        text.contains("Shader cache: (profile: /cache/shaders)"),
        "an unset shader cache shows the profile's"
    );
    assert!(
        text.contains("Wrappers: gamemoderun mangohud"),
        "wrappers render"
    );

    // Enter on Args opens a prompt prefilled with the current value.
    browser.game_config_index = 3;
    browser.game_config_input = Some(r#"-dx11 "My Save""#.to_string());
    let text = render(70, 16, |f| {
        {
            let vm = gaki_tui::screens::game_config::view_model::build(&browser);
            gaki_tui::screens::game_config::view::draw(f, Rect::new(0, 0, 70, 16), &vm)
        };
    });
    assert!(
        text.contains(r#"Arguments: -dx11 "My Save"_"#),
        "the prompt shows the typed text"
    );
    for gone in ["Forced Proton", "Runner", "Launch script"] {
        assert!(!text.contains(gone), "{gone} row is gone");
    }
}

#[test]
fn launch_targets_parse_and_map_to_play_opts() {
    let target = LaunchTarget {
        id: "windows-host".into(),
        platform: "windows".into(),
        steam_mode: Some("host".into()),
        available: true,
        flags: ["--platform", "windows", "--steam"]
            .map(String::from)
            .to_vec(),
        ..Default::default()
    };
    assert_eq!(target.label(), "Windows · host Steam");
    let opts = target.play_opts();
    assert_eq!(opts.platform.as_deref(), Some("windows"));
    assert!(opts.steam, "the host target bridges to Steam");

    let auto = LaunchTarget {
        platform: "windows".into(),
        steam_mode: Some("auto".into()),
        flags: ["--platform", "windows"].map(String::from).to_vec(),
        ..Default::default()
    };
    assert_eq!(auto.label(), "Windows · Steam if running");
    assert!(!auto.play_opts().steam);

    let native = LaunchTarget {
        platform: "linux".into(),
        flags: ["--platform", "linux", "--steam"]
            .map(String::from)
            .to_vec(),
        ..Default::default()
    };
    assert!(native.play_opts().steam, "native --steam flag carries over");
}

#[test]
fn launch_targets_overlay_renders_targets() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.show_launch_targets = true;
    browser.launch_targets = vec![
        LaunchTarget {
            id: "linux".to_string(),
            platform: "linux".to_string(),
            available: true,
            default: true,
            ..Default::default()
        },
        LaunchTarget {
            id: "windows".to_string(),
            platform: "windows".to_string(),
            steam_mode: Some("auto".to_string()),
            missing: Some("build".to_string()),
            ..Default::default()
        },
    ];
    let text = render(70, 10, |f| {
        let vm = gaki_tui::screens::launch_targets::view_model::build(&browser);
        gaki_tui::screens::launch_targets::view::draw(f, Rect::new(0, 0, 70, 10), &vm);
    });
    assert!(text.contains("Linux (native)"), "native target renders");
    assert!(text.contains("[default]"), "default target is tagged");
    assert!(
        text.contains("missing: build"),
        "unavailable target says why"
    );

    // The unavailable target refuses to launch and says so.
    browser.launch_targets_index = 1;
    assert!(browser.selected_launch_target().is_none());
    assert!(browser.launch_targets_status.contains("build"));
    browser.launch_targets_index = 0;
    assert!(browser.selected_launch_target().is_some());
}

#[cfg(feature = "collections")]
#[test]
fn collections_overlay_renders_list() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.show_collections = true;
    browser.collections = vec![Collection {
        id: "uc-1".to_string(),
        name: "Favourites".to_string(),
        kind: "static".to_string(),
        dynamic: false,
        count: Some(7),
        app_ids: vec![1, 2, 3],
    }];
    let text = render(70, 12, |f| {
        {
            let vm = gaki_tui::screens::collections::view_model::build(&browser);
            gaki_tui::screens::collections::view::draw(f, Rect::new(0, 0, 70, 12), &vm)
        };
    });
    assert!(text.contains("Collections"), "overlay title renders");
    assert!(text.contains("Favourites"), "collection name renders");
    assert!(text.contains("7 games"), "collection count renders");
}

#[cfg(feature = "collections")]
fn favourites() -> Collection {
    Collection {
        id: "uc-1".to_string(),
        name: "Favourites".to_string(),
        kind: "static".to_string(),
        dynamic: false,
        count: Some(7),
        app_ids: vec![1, 2, 3],
    }
}

/// `e` opens a rename prompt prefilled with the name; an empty name is
/// refused and keeps the prompt; Esc drops it. (Committing a real rename
/// would write the collections store, so it stays out of this test.)
#[cfg(feature = "collections")]
#[test]
fn collection_rename_prompt() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.show_collections = true;
    browser.collections = vec![favourites()];

    browser.begin_collection_rename();
    assert_eq!(browser.collections_input.as_deref(), Some("Favourites"));
    assert_eq!(browser.collections_renaming.as_deref(), Some("Favourites"));
    let draw = |browser: &Browser| {
        render(80, 12, |f| {
            {
                let vm = gaki_tui::screens::collections::view_model::build(browser);
                gaki_tui::screens::collections::view::draw(f, Rect::new(0, 0, 80, 12), &vm)
            };
        })
    };
    let text = draw(&browser);
    assert!(
        text.contains("Rename \"Favourites\" to: Favourites_"),
        "{text}"
    );

    for _ in 0.."Favourites".len() {
        browser.collections_input_pop();
    }
    browser.commit_collection_input();
    assert!(
        browser.collections_input.is_some(),
        "empty name keeps the prompt"
    );
    assert!(draw(&browser).contains("can't be empty"));

    browser.cancel_collection_input();
    assert!(browser.collections_input.is_none());
    assert!(browser.collections_renaming.is_none());
}

/// `x` asks before deleting; "no" leaves the collection alone.
#[cfg(feature = "collections")]
#[test]
fn collection_delete_asks_first() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.show_collections = true;
    browser.collections = vec![favourites()];

    browser.begin_collection_delete();
    assert_eq!(browser.collections_delete.as_deref(), Some("Favourites"));
    let text = render(90, 12, |f| {
        {
            let vm = gaki_tui::screens::collections::view_model::build(&browser);
            gaki_tui::screens::collections::view::draw(f, Rect::new(0, 0, 90, 12), &vm)
        };
    });
    assert!(
        text.contains("Delete the collection \"Favourites\"?"),
        "{text}"
    );

    browser.answer_collection_delete(false);
    assert!(browser.collections_delete.is_none());
    assert_eq!(browser.collections.len(), 1, "nothing deleted");
    assert!(browser.collections_status.is_empty());
}

fn settings_screen(view: &SettingsView, width: u16, height: u16) -> String {
    render(width, height, |f| {
        let vm = gaki_tui::screens::settings::view_model::build(view);
        gaki_tui::screens::settings::view::draw(f, Rect::new(0, 0, width, height), &vm)
    })
}

fn key_index(key: &str) -> usize {
    SPECS.iter().position(|s| s.key == key).unwrap()
}

/// Every key is listed; a set key shows its value, an unset one its
/// default; the footer describes the highlighted key.
#[test]
fn settings_list_every_key_with_values_and_defaults() {
    let mut values = vec![None; SPECS.len()];
    values[key_index("proxy")] = Some("http://host:8080".to_string());
    let mut view = SettingsView::with_values(values);
    view.selected = key_index("proxy");
    let text = settings_screen(&view, 110, 26);
    for spec in SPECS {
        assert!(text.contains(spec.label), "{} listed: {text}", spec.key);
    }
    assert!(text.contains("http://host:8080"), "{text}");
    assert!(
        text.contains("(experimental)"),
        "unset shows default: {text}"
    );
    assert!(
        text.contains("proxy · default: direct connection"),
        "{text}"
    );
    assert!(text.contains("[x] back to the default"), "{text}");
}

/// The prompt shows the typed text; a confirm shows its question.
#[test]
fn settings_prompt_and_confirm_render() {
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.selected = key_index("proxy");
    view.input = Some("http://new:1".to_string());
    let text = settings_screen(&view, 110, 26);
    assert!(text.contains("http://new:1_"), "{text}");
    assert!(text.contains("empty unsets it"), "{text}");

    view.input = None;
    view.confirm = Some(Pending {
        index: key_index("secret_store"),
        value: Some("memory".to_string()),
    });
    let text = settings_screen(&view, 110, 26);
    assert!(
        text.contains("Change where the session tokens are kept?"),
        "{text}"
    );
    assert!(text.contains("[y] yes"), "{text}");
}

/// The highlight moves within the keys and stays on screen.
#[test]
fn settings_highlight_stays_visible() {
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.settings = SettingsView::with_values(vec![None; SPECS.len()]);
    browser.settings_move(100);
    assert_eq!(browser.settings.selected, SPECS.len() - 1);
    let text = settings_screen(&browser.settings, 110, 12);
    assert!(text.contains("Session tokens"), "{text}");
    browser.settings_move(-100);
    assert_eq!(browser.settings.selected, 0);
}

/// The Profiles tab lists the profiles (default marked) beside the
/// highlighted one's file, games, issues and TOML.
#[test]
fn settings_profiles_tab_renders() {
    use gaki_core::config::{Profile, Runner};
    use gaki_tui::app::steam::{ProfileRow, Profiles};
    use gaki_tui::screens::settings::{ProfileEditor, ProfilesTab, Tab};
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.tab = Tab::Profiles;
    let mut tab = ProfilesTab::with(Profiles {
        dir: "/cfg/profiles".into(),
        rows: vec![
            ProfileRow {
                name: "proton".into(),
                path: "/cfg/profiles/proton.toml".into(),
                is_default: true,
                games: vec!["portal (400)".into()],
                issues: Vec::new(),
                toml: "name = \"proton\"\nrunner = \"proton\"\n".into(),
                profile: Profile::new("proton", Runner::Proton),
                editable: true,
            },
            ProfileRow {
                name: "wine".into(),
                path: "/cfg/profiles/wine.toml".into(),
                is_default: false,
                games: Vec::new(),
                issues: vec!["error: profile wine: no runner".into()],
                toml: String::new(),
                profile: Profile::new("wine", Runner::Wine),
                editable: false,
            },
        ],
        errors: vec!["broken.toml: bad syntax".into()],
    });
    let text = settings_screen(
        &{
            view.profiles_tab = Some(tab.clone());
            view.clone()
        },
        110,
        26,
    );
    assert!(text.contains("Profiles"), "{text}");
    assert!(text.contains("proton  default"), "{text}");
    assert!(text.contains("/cfg/profiles/proton.toml"), "{text}");
    assert!(text.contains("portal (400)"), "{text}");
    assert!(text.contains("runner = \"proton\""), "{text}");
    assert!(text.contains("broken.toml: bad syntax"), "{text}");
    assert!(text.contains("[d] make default"), "{text}");
    assert!(text.contains("[a] new"), "{text}");

    // The editor replaces the detail pane: one row per setting.
    let mut editing = tab.clone();
    editing.editor = Some(ProfileEditor {
        name: "proton".into(),
        field: 3,
        input: None,
    });
    view.profiles_tab = Some(editing);
    let text = settings_screen(&view, 110, 26);
    assert!(text.contains("Editing proton"), "{text}");
    assert!(text.contains("Prefix"), "{text}");
    assert!(text.contains("(each game its own compatdata)"), "{text}");
    assert!(text.contains("DLL overrides"), "{text}");
    assert!(text.contains("[x] remove"), "{text}");

    tab.selected = 1;
    view.profiles_tab = Some(tab);
    let text = settings_screen(&view, 110, 26);
    assert!(text.contains("no runner"), "{text}");
    assert!(text.contains("no game names it"), "{text}");
}

/// `a` makes a profile and opens its editor; `Enter` cycles or types a
/// setting, `x` removes it, and `x` in the list deletes the profile after a
/// y/n. The file keeps its comments.
#[test]
fn settings_profiles_are_created_edited_and_deleted() {
    use gaki_tui::screens::settings::{ProfileField, Tab};
    isolate_config();
    let dir = gaki_core::core::config::config_dir()
        .unwrap()
        .join("profiles");
    let path = dir.join("tui-made.toml");
    let _ = std::fs::remove_file(&path);
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.settings = SettingsView::with_values(vec![None; SPECS.len()]);
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Profiles);

    browser.begin_new_profile();
    assert!(browser.profile_prompt_open());
    for c in "tui-made".chars() {
        browser.profile_edit_input_push(c);
    }
    browser.commit_profile_edit_input();
    assert!(browser.profile_editor_open(), "{}", browser.settings.status);
    assert!(path.is_file());
    std::fs::write(&path, std::fs::read_to_string(&path).unwrap() + "# kept\n").unwrap();
    browser.close_profile_editor();
    browser.settings_tab(false);
    browser.settings_tab(true);
    let row = browser
        .settings
        .profiles_tab
        .as_ref()
        .unwrap()
        .data
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .position(|r| r.name == "tui-made")
        .unwrap();
    browser.settings.profiles_tab.as_mut().unwrap().selected = row;
    browser.edit_profile();

    let to = |browser: &mut Browser, field: ProfileField| {
        let index = ProfileField::ALL.iter().position(|f| *f == field).unwrap();
        browser.profile_field_move(-20);
        browser.profile_field_move(index as isize);
    };
    // Steam cycles: (default) → auto.
    to(&mut browser, ProfileField::Steam);
    browser.profile_field_activate();
    // Variables are typed; a bad one keeps the prompt.
    to(&mut browser, ProfileField::Env);
    browser.profile_field_activate();
    for c in "NOT_A_PAIR".chars() {
        browser.profile_edit_input_push(c);
    }
    browser.commit_profile_edit_input();
    assert!(browser.profile_prompt_open());
    assert!(
        browser.settings.status.starts_with("Invalid"),
        "{}",
        browser.settings.status
    );
    browser.cancel_profile_edit_input();
    browser.profile_field_activate();
    for c in "DXVK_HUD=fps".chars() {
        browser.profile_edit_input_push(c);
    }
    browser.commit_profile_edit_input();
    // A wrapper, then removed again with `x`.
    to(&mut browser, ProfileField::Wrappers);
    browser.profile_field_activate();
    for c in "mangohud".chars() {
        browser.profile_edit_input_push(c);
    }
    browser.commit_profile_edit_input();
    browser.profile_field_unset();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(text.contains("steam = \"auto\""), "{text}");
    assert!(text.contains("DXVK_HUD = \"fps\""), "{text}");
    assert!(!text.contains("mangohud"), "{text}");
    assert!(text.contains("# kept"), "{text}");

    browser.close_profile_editor();
    browser.begin_delete_profile();
    assert!(browser.profile_delete_confirm_open());
    browser.answer_delete_profile(true);
    assert!(!path.exists(), "{}", browser.settings.status);
}

/// The Check tab shows the findings, or that there are none.
#[test]
fn settings_check_tab_renders() {
    use gaki_tui::app::steam::CheckFinding;
    use gaki_tui::screens::settings::{CheckTab, Tab};
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.tab = Tab::Check;
    view.check = Some(CheckTab::with(Vec::new()));
    assert!(settings_screen(&view, 100, 16).contains("No problems found."));

    view.check = Some(CheckTab::with(vec![
        CheckFinding {
            error: true,
            text: "error: config.toml: bad".into(),
        },
        CheckFinding {
            error: false,
            text: "warning: scripts/1.sh: old".into(),
        },
    ]));
    let text = settings_screen(&view, 100, 16);
    assert!(text.contains("error: config.toml: bad"), "{text}");
    assert!(text.contains("warning: scripts/1.sh: old"), "{text}");
    assert!(text.contains("[r] check again"), "{text}");
}

/// Tab and Shift-Tab cycle the tabs; the check runs and the daemons are
/// listed when their tabs are shown.
#[test]
fn settings_tabs_cycle() {
    use gaki_tui::screens::settings::Tab;
    isolate_config();
    let mut browser = Browser::new(vec![game(1, "Alpha", true)]);
    browser.settings = SettingsView::with_values(vec![None; SPECS.len()]);
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Profiles);
    assert!(browser.settings.profiles_tab.is_some(), "profiles loaded");
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Check);
    assert!(browser.settings.check.is_some(), "check ran");
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Daemons);
    assert!(browser.settings.daemons.is_some(), "daemons listed");
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Clean);
    assert!(browser.settings.clean.is_some(), "clean scan started");
    browser.settings_tab(true);
    assert_eq!(browser.settings.tab, Tab::Settings);
    browser.settings_tab(false);
    assert_eq!(browser.settings.tab, Tab::Clean);
}

#[test]
fn every_game_links_to_steam_protondb_steamdb_and_the_proton_tracker() {
    isolate_config();
    for installed in [true, false] {
        let browser = Browser::new(vec![game(1, "Alpha", installed)]);
        let rows = browser.action_candidates();
        for (action, key) in [
            (Action::SteamPage, "E"),
            (Action::ProtonDb, "B"),
            (Action::ProtonIssues, "T"),
            (Action::SteamDb, "Z"),
        ] {
            let row = rows.iter().find(|r| r.action == action).expect("link row");
            assert_eq!(row.category, "Links");
            assert_eq!(row.key(), key);
        }
    }
    assert_eq!(
        Link::Steam.url(945360),
        "https://store.steampowered.com/app/945360"
    );
    assert_eq!(
        Link::ProtonDb.url(945360),
        "https://www.protondb.com/app/945360"
    );
    assert!(Link::ProtonIssues.url(945360).ends_with("+945360"));
    assert_eq!(
        Link::SteamDb.url(945360),
        "https://steamdb.info/app/945360/"
    );
    assert_eq!(
        Link::SteamDbDepot.url(945361),
        "https://steamdb.info/depot/945361/manifests/"
    );
}

fn daemon(pid: u32, config_dir: Option<&str>) -> gaki_app::daemon::GakiProcess {
    gaki_app::daemon::GakiProcess {
        pid,
        is_daemon: true,
        command: format!("gaki-cli --config-dir {} daemon", config_dir.unwrap_or("-")),
        config_dir: config_dir.map(str::to_string),
        socket: None,
    }
}

#[test]
fn settings_daemons_tab_lists_and_confirms() {
    use gaki_tui::screens::settings::{DaemonsTab, StopConfirm, Tab};
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.tab = Tab::Daemons;
    view.daemons = Some(DaemonsTab::with(vec![
        daemon(4242, None),
        daemon(4300, Some("/home/me/.config/gaki-test")),
    ]));
    let screen = settings_screen(&view, 120, 24);
    assert!(screen.contains(" Daemons "), "{screen}");
    assert!(screen.contains("▶ 4242"), "{screen}");
    assert!(screen.contains("/home/me/.config/gaki-test"), "{screen}");
    assert!(screen.contains("(default)"), "{screen}");
    assert!(
        screen.contains("gaki-cli --config-dir - daemon"),
        "{screen}"
    );
    assert!(screen.contains("[S] stop all"), "{screen}");

    view.daemons.as_mut().unwrap().confirm = Some(StopConfirm {
        pids: vec![4242, 4300],
        all: true,
    });
    let screen = settings_screen(&view, 120, 24);
    assert!(screen.contains("Stop all 2 daemons?"), "{screen}");
    assert!(screen.contains("[y] yes"), "{screen}");
}

#[test]
fn settings_daemons_tab_says_when_none_run() {
    use gaki_tui::screens::settings::{DaemonsTab, Tab};
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.tab = Tab::Daemons;
    view.daemons = Some(DaemonsTab::with(Vec::new()));
    let screen = settings_screen(&view, 100, 20);
    assert!(
        screen.contains("No gaki-cli daemon is running."),
        "{screen}"
    );
}

/// The Clean tab lists each kind with its size and a total, and asks
/// before deleting.
#[test]
fn clean_tab_lists_kinds_and_asks() {
    use gaki_app::clean::{Item, Kind};
    let item = |kind, bytes| Item {
        kind,
        path: "/nonexistent".into(),
        bytes,
        keep_dir: false,
        app_id: None,
    };
    let mut view = SettingsView::with_values(vec![None; SPECS.len()]);
    view.tab = Tab::Clean;
    view.clean = Some(CleanTab::with(vec![
        item(Kind::Images, 2048),
        item(Kind::Shaders, 1024),
        item(Kind::Shaders, 1024),
    ]));
    let text = settings_screen(&view, 100, 20);
    assert!(text.contains("images"), "{text}");
    assert!(text.contains("2.00 KiB  2 item(s)"), "{text}");
    assert!(text.contains("4.00 KiB"), "{text}");
    assert!(text.contains("[x] delete"), "{text}");

    view.clean.as_mut().unwrap().confirm = true;
    let text = settings_screen(&view, 100, 20);
    assert!(text.contains("Delete all of this (4.00 KiB)?"), "{text}");
}

/// The TUI's cache goes in the test's config directory, as gaki-core's do: the tests used to
/// point `XDG_CACHE_HOME` there with `set_var`, while other test threads could read it.
#[test]
fn the_tui_cache_follows_the_config_dir() {
    isolate_config();
    let config = gaki_core::core::config::config_dir().unwrap();
    let cache = gaki_tui::utils::paths::cache_directory().unwrap();
    assert!(
        cache.starts_with(&config),
        "{} is outside {}",
        cache.display(),
        config.display()
    );
}
