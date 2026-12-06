//! A custom `keybinds.toml` changes what the help, the status-bar hints and
//! the Actions menu show. The keymap is process-global, so this file holds
//! one test that installs it before anything reads it.

use gaki_tui::app::browser::{Action, Browser};
use gaki_tui::app::game::Game;
use gaki_tui::app::steam::LibraryGame;
use gaki_tui::keymap::{self, Keymap, LibraryAction};
use ratatui::Terminal;
use ratatui::backend::TestBackend;

fn render<F: FnOnce(&mut ratatui::Frame)>(w: u16, h: u16, draw: F) -> String {
    let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
    terminal.draw(draw).unwrap();
    terminal
        .backend()
        .buffer()
        .content
        .iter()
        .map(|c| c.symbol())
        .collect()
}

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

#[test]
fn a_custom_keymap_shows_everywhere() {
    isolate_config();
    keymap::install(
        Keymap::parse(
            "[library]\nfilter = \"ctrl+f\"\nfavourite = \"*\"\nhide = []\nsteam_page = [\"e\", \"F5\"]\nachievements = \"alt+a\"\n[installs]\npause = \"z\"\n[overlay]\ndown = [\"j\", \"ctrl+n\"]\n[friends]\nprofile = \"alt+v\"\n[dlc]\nenable = \"+\"\n",
        )
        .unwrap(),
    );
    assert_eq!(keymap::get().label(LibraryAction::SteamPage), "e / F5");

    let help = render(100, 120, |f| {
        let vm = gaki_tui::screens::help::view_model::build(0);
        gaki_tui::screens::help::view::draw(f, f.area(), &vm)
    });
    assert!(help.contains("ctrl+f"), "{help}");
    assert!(help.contains("e / F5"), "{help}");
    assert!(help.contains("alt+a"), "{help}");
    #[cfg(feature = "social")]
    assert!(help.contains("alt+v"), "{help}");

    let dlc = render(80, 10, |f| {
        let browser = Browser::new(Vec::new());
        let vm = gaki_tui::screens::dlc::view_model::build(&browser);
        gaki_tui::screens::dlc::view::draw(f, f.area(), &vm)
    });
    assert!(dlc.contains("[+] enable"), "{dlc}");

    let browser = Browser::new(vec![Game::from_library(LibraryGame {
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
    let footer = render(160, 2, |f| {
        f.render_widget(
            gaki_tui::screens::library::widgets::status_bar::render(
                &gaki_tui::screens::library::widgets::status_bar::props(&browser, None),
            ),
            f.area(),
        )
    });
    assert!(footer.contains("[ctrl+f] filter"), "{footer}");
    assert!(footer.contains("[*] fav"), "{footer}");

    #[cfg(feature = "install")]
    {
        let view = gaki_tui::screens::installs::InstallsView::with_rows(Vec::new());
        let installs = render(160, 10, |f| {
            let vm = gaki_tui::screens::installs::view_model::build(&view);
            gaki_tui::screens::installs::view::draw(f, f.area(), &vm)
        });
        assert!(installs.contains("[z] pause"), "{installs}");
        assert!(!installs.contains("[p] pause"), "{installs}");
    }
    assert_eq!(
        keymap::get().overlay_action(gaki_tui::keymap::Key::ctrl('n')),
        Some(gaki_tui::keymap::OverlayAction::Down)
    );

    let rows = browser.action_candidates();
    let key = |action| rows.iter().find(|r| r.action == action).unwrap().key();
    assert_eq!(key(Action::SteamPage), "e");
    assert_eq!(key(Action::Hide), "");
    assert_eq!(key(Action::Achievements), "alt+a");
}
