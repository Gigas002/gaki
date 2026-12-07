//! The library as plain values: each widget's props.

use crate::app::browser::{Browser, View};
use crate::screens::library::widgets::{detail, game_list, status_bar, tabs};

#[cfg(test)]
mod tests;

/// The library window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryVm {
    /// The filter tabs.
    pub tabs: tabs::Props,
    /// The Friends & Chat tab, in its own box.
    #[cfg(feature = "social")]
    pub friends_tab: tabs::Props,
    /// The game list, or the friends.
    pub left: Left,
    /// The highlighted game's details.
    pub detail: detail::Props,
    /// The status bar.
    pub status: status_bar::Props,
}

/// The left pane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Left {
    /// The game list under a library filter.
    Games(game_list::Props),
    /// The Friends & Chat panel, when its tab is selected.
    #[cfg(feature = "social")]
    Friends(crate::screens::friends::view_model::FriendsVm),
}

/// The library for `browser`, with `account` as the signed-in name and
/// `friends_rows` rows for the Friends panel's list.
pub fn build(browser: &Browser, account: Option<&str>, friends_rows: usize) -> LibraryVm {
    let left = match browser.view {
        #[cfg(feature = "social")]
        View::Friends => Left::Friends(crate::screens::friends::view_model::build(
            browser,
            friends_rows,
        )),
        View::Library => Left::Games(game_list::props(browser)),
    };
    #[cfg(not(feature = "social"))]
    let _ = friends_rows;
    LibraryVm {
        tabs: tabs::library(browser),
        #[cfg(feature = "social")]
        friends_tab: tabs::friends(browser),
        left,
        detail: detail::props(browser.selected().as_ref(), browser.expand_description),
        status: status_bar::props(browser, account),
    }
}
