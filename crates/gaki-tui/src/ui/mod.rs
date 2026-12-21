//! The frame: [`draw`] renders one frame of the library window, the library screen
//! once signed in and the sign-in screens before. [`theme`] keeps the theme in
//! effect, and the helpers below draw the design system's pieces in it. The screens
//! themselves are in [`crate::screens`].

pub mod theme;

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
    /// The background (the wide header).
    pub background: Option<&'a ImgBuf>,
    /// The cover.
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
        crate::screens::library::draw(frame, browser, account.as_deref(), art, marquee_tick);
    } else {
        crate::screens::login::view::draw(
            frame,
            &crate::screens::login::view_model::build(app, client),
        );
    }
}

/// A [`Paragraph`] in a standard panel over the panel fill, in the theme in effect
/// (`gaki_tui_ui::molecules::text_panel::paneled_paragraph`): the frame of the scrollable list
/// overlays.
pub fn paneled_paragraph(content: impl Into<Text<'static>>, title: String) -> Paragraph<'static> {
    gaki_tui_ui::molecules::text_panel::paneled_paragraph(theme::get(), content, title)
}

/// The one-line text entry overlay in the theme in effect
/// (`gaki_tui_ui::molecules::prompt::prompt_overlay`): the move/relink/import path prompts and
/// the friend search.
pub fn prompt_overlay(label: &str, value: &str, status: &str, title: &str) -> Paragraph<'static> {
    gaki_tui_ui::molecules::prompt::prompt_overlay(theme::get(), label, value, status, title)
}

pub use gaki_tui_ui::atoms::area::centered_rect;
pub use gaki_tui_ui::atoms::marker::selection_marker;

/// The single dimmed row a list overlay shows when it has no entries, in the theme
/// in effect (`gaki_tui_ui::atoms::empty_row::empty_list_rows`).
pub fn empty_list_rows(message: impl Into<String>) -> Vec<ListItem<'static>> {
    gaki_tui_ui::atoms::empty_row::empty_list_rows(theme::get(), message)
}

/// `secs` as `YYYY-MM-DD HH:MM` (UTC).
#[cfg(any(feature = "cloud", feature = "install"))]
pub(crate) fn date_time(secs: u64) -> String {
    let secs = secs as i64;
    let day = secs.rem_euclid(86_400);
    format!(
        "{} {:02}:{:02}",
        gaki_core::steam_client::unix_to_ymd(secs),
        day / 3600,
        (day % 3600) / 60
    )
}
