//! The library window: filter tabs, the game list (or the Friends panel), the detail
//! pane over the game's art, the status bar, and any open overlay. Its pieces are
//! widgets: each a plain-value `Props`, built from the library's state, and a render.
//! The state is [`Browser`]; [`view_model`] gathers the widgets' props, [`view`] lays
//! them out and draws them, and [`overlays`] draws the open overlays on top.
//!
//! ```text
//! ╭Library────────────────────────────────────────────────────╮╭Friends, Chat────╮
//! │ All │ Installed │ Updates │ Favourites                    ││ Friends         │
//! ╰───────────────────────────────────────────────────────────╯╰─────────────────╯
//! ╭All (6)───────────────────────╮╭Detail────────────────────────────────────────╮
//! │▶ ▲ Celeste  update           ││                                              │
//! │  ○ Ferris Quest: The Very Lon││                                              │
//! │  ● Hades                     ││ID            Name                            │
//! │  ● Outer Wilds               ││3             Celeste                         │
//! │  ● Portal 2                  ││                                              │
//! │  ○ Stardew Valley            ││Homepage                                      │
//! │                              ││Developer     -                               │
//! │                              ││Publisher     -                               │
//! │                              ││Proton Tier   -                               │
//! │                              ││                                              │
//! │                              ││Playtime      1.0 h                           │
//! │                              ││Last 2 weeks  6 min                           │
//! │                              ││Last played   2023-11-14                      │
//! │                              ││                                              │
//! │                              ││State         update available                │
//! │                              ││Installation  /games/Celeste                  │
//! │                              ││Size          12.35 GB                        │
//! ╰──────────────────────────────╯╰──────────────────────────────────────────────╯
//! 6/6 shown  ·  ● 4 installed  ·  ▲ 1 updates  ·  sort: name       gaki-tui v0.1.0
//! [/] filter  [Tab] view  [s] sort  [Enter] actions  [d] install  [f] fav  [r] ref
//! ```

use ratatui::Frame;

use crate::app::AppResult;
use crate::app::browser::Browser;
use crate::app::keys::Flow;
use crate::app::library::Library;
use crate::keymap::Key;
use crate::ui::Art;

mod keys;
pub mod overlays;
pub mod view;
pub mod view_model;
pub mod widgets;

/// Handle a key in the library: the Actions menu or the open overlay takes it
/// first, the base keymap otherwise.
pub(crate) fn key(lib: &mut Library, key: Key) -> AppResult<Flow> {
    // Any keypress dismisses the previous action's notice (this action sets
    // it again if it fails too).
    lib.browser.notice = None;
    if lib.browser.show_actions {
        crate::screens::actions::key(lib, key)?;
    } else if !keys::overlays::key(lib, key)? {
        return keys::base(lib, key);
    }
    Ok(Flow::Continue)
}

/// Draw the library and its open overlays. `account` is the signed-in name for the
/// status bar, and `marquee_tick` scrolls the highlighted row's name when it doesn't
/// fit.
pub fn draw(
    frame: &mut Frame,
    browser: &mut Browser,
    account: Option<&str>,
    art: Art,
    marquee_tick: usize,
) {
    let areas = view::layout(frame.area());
    let vm = view_model::build(browser, account, view::friends_rows(&areas));
    view::draw(frame, &areas, &vm, &mut browser.state, art, marquee_tick);
    overlays::draw(frame, browser);
}
