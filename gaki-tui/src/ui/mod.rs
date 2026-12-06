//! Everything drawn on screen. [`draw`] renders one frame of the library
//! window, and `chat::window` one of the stand-alone chat window. The other
//! submodules are one element each: pure builders that render from the app
//! state plus the shared [`crate::ui::theme`].

pub mod account;
pub mod achievements;
pub mod actions;
#[cfg(feature = "art")]
pub mod artwork;
#[cfg(feature = "versioning")]
pub mod branches;
#[cfg(feature = "social")]
pub mod chat;
#[cfg(feature = "cloud")]
pub mod cloud;
#[cfg(feature = "collections")]
pub mod collections;
pub mod config;
#[cfg(any(feature = "install", feature = "social"))]
pub mod confirm;
pub mod depots;
pub mod detail;
pub mod dlc;
#[cfg(feature = "social")]
pub mod friend_add;
#[cfg(feature = "social")]
pub mod friends;
pub mod game_config;
pub mod game_info;
pub mod help;
#[cfg(feature = "install")]
pub mod import;
#[cfg(feature = "install")]
pub mod install_picker;
#[cfg(feature = "install")]
pub mod installs;
#[cfg(feature = "inventory")]
pub mod inventory;
pub mod launch;
pub mod launch_targets;
pub mod library;
pub mod list;
pub mod login;
#[cfg(feature = "market")]
pub mod market;
#[cfg(feature = "market")]
pub mod market_search;
#[cfg(feature = "install")]
pub mod move_game;
pub mod overlays;
pub mod proton;
#[cfg(feature = "install")]
pub mod relink;
pub mod running;
#[cfg(feature = "store")]
pub mod shop;
pub mod status;
#[cfg(feature = "store")]
pub mod store;
pub mod tabs;
pub mod theme;
#[cfg(feature = "social")]
pub mod user_profile;
#[cfg(feature = "versioning")]
pub mod versions;
#[cfg(feature = "inventory")]
pub mod wallet;
#[cfg(feature = "workshop")]
pub mod workshop;

use ratatui::Frame;
use ratatui::text::Text;
use ratatui::widgets::{Block, ListItem, Paragraph};

use crate::app::browser::Browser;
use crate::app::client::Client;
use crate::app::{App, Mode};
use crate::utils::image::ImgBuf;

/// The art loaded for the highlighted game, if any.
#[derive(Clone, Copy, Default)]
pub struct Art<'a> {
    pub background: Option<&'a ImgBuf>,
    pub cover: Option<&'a ImgBuf>,
}

/// Draw one frame of the library window: the library itself in
/// `Mode::Browse`, and the matching sign-in or status screen otherwise.
pub fn draw(
    frame: &mut Frame,
    app: &App,
    browser: &mut Browser,
    client: &Client,
    art: Art,
    marquee_tick: usize,
) {
    frame.render_widget(Block::default().style(theme::canvas()), frame.area());
    if app.mode == Mode::Browse {
        let account = client.get_account();
        library::draw(
            frame,
            browser,
            account.as_deref(),
            art.background,
            art.cover,
            marquee_tick,
        );
    } else {
        login::draw(frame, app, client);
    }
}

/// A [`Paragraph`] in a standard panel over the panel fill, in the theme in effect
/// (`gaki_tui_ui::molecules::paneled_paragraph`): the frame of the scrollable list
/// overlays.
pub fn paneled_paragraph(content: impl Into<Text<'static>>, title: String) -> Paragraph<'static> {
    gaki_tui_ui::molecules::paneled_paragraph(theme::get(), content, title)
}

/// The one-line text entry overlay in the theme in effect
/// (`gaki_tui_ui::molecules::prompt_overlay`): the move/relink/import path prompts and
/// the friend search.
pub fn prompt_overlay(label: &str, value: &str, status: &str, title: &str) -> Paragraph<'static> {
    gaki_tui_ui::molecules::prompt_overlay(theme::get(), label, value, status, title)
}

pub use gaki_tui_ui::atoms::{centered_rect, selection_marker};

/// The single dimmed row a list overlay shows when it has no entries, in the theme
/// in effect (`gaki_tui_ui::atoms::empty_list_rows`).
pub fn empty_list_rows(message: impl Into<String>) -> Vec<ListItem<'static>> {
    gaki_tui_ui::atoms::empty_list_rows(theme::get(), message)
}

/// `secs` as `YYYY-MM-DD HH:MM` (UTC).
#[cfg(any(feature = "cloud", feature = "install"))]
pub(crate) fn date_time(secs: u64) -> String {
    let secs = secs as i64;
    let day = secs.rem_euclid(86_400);
    format!(
        "{} {:02}:{:02}",
        libgaki::steam_client::unix_to_ymd(secs),
        day / 3600,
        (day % 3600) / 60
    )
}
