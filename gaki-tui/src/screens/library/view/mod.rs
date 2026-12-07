//! Draws the library from its view model: the tab boxes on top, the left pane and
//! the detail pane over the art in the middle, the status bar at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::ListState;

use crate::screens::library::view_model::{Left, LibraryVm};
use crate::screens::library::widgets::{detail, game_list, status_bar, tabs};
use crate::ui::Art;

#[cfg(test)]
mod tests;

/// Where the library's parts go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Areas {
    /// The filter tabs.
    pub tabs: Rect,
    /// The Friends & Chat tab's box (empty without `social`).
    pub friends_tab: Rect,
    /// The game list or the friends.
    pub left: Rect,
    /// The details.
    pub detail: Rect,
    /// The status bar.
    pub status: Rect,
}

/// The parts' places in `area`: the tabs, a 40/60 split of the body, the status bar.
pub fn layout(area: Rect) -> Areas {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(2),
            Constraint::Length(2),
        ])
        .split(area);
    // The library filters on the left and the Friends & Chat tab in its own box
    // on the right, each with its own headline. Without `social` the filters
    // take it all.
    let (tabs, friends_tab) = if cfg!(feature = "social") {
        let top = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(20), Constraint::Length(19)])
            .split(chunks[0]);
        (top[0], top[1])
    } else {
        (chunks[0], Rect::default())
    };
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(chunks[1]);
    Areas {
        tabs,
        friends_tab,
        left: body[0],
        detail: body[1],
        status: chunks[2],
    }
}

/// The rows the Friends panel's list gets: the left pane's inside.
pub fn friends_rows(areas: &Areas) -> usize {
    areas.left.height.saturating_sub(2) as usize
}

/// Draw the library. `list` is the game list's selection, `art` the highlighted
/// game's art, and `marquee_tick` steps the highlighted row's marquee.
pub fn draw(
    frame: &mut Frame,
    areas: &Areas,
    vm: &LibraryVm,
    list: &mut ListState,
    art: Art,
    marquee_tick: usize,
) {
    frame.render_widget(tabs::render(&vm.tabs), areas.tabs);
    #[cfg(feature = "social")]
    frame.render_widget(tabs::render(&vm.friends_tab), areas.friends_tab);

    match &vm.left {
        #[cfg(feature = "social")]
        Left::Friends(friends) => crate::screens::friends::view::draw(frame, areas.left, friends),
        Left::Games(games) => frame.render_stateful_widget(
            game_list::render(games, areas.left.width, marquee_tick),
            areas.left,
            list,
        ),
    }

    // The detail pane: the art painted as its background, the details listed on
    // top, bottom-aligned so the portrait cover fills the region above
    // `ID | Name`. The art is cleared while scrolling (the app drops it on a
    // selection change), so nothing paints or resizes mid-scroll.
    let pane = areas.detail;
    let inner = Rect {
        x: pane.x + 1,
        y: pane.y + 1,
        width: pane.width.saturating_sub(2),
        height: pane.height.saturating_sub(2),
    };
    let desc_width = detail::value_width(inner.width).saturating_sub(1);
    let content_h = detail::content_height(&vm.detail, desc_width).min(inner.height);
    #[cfg(feature = "art")]
    crate::screens::library::widgets::artwork::paint(
        frame,
        inner,
        art.background,
        art.cover,
        content_h,
    );
    #[cfg(not(feature = "art"))]
    let _ = (art, content_h);
    frame.render_widget(detail::render(&vm.detail, desc_width, inner.height), pane);

    frame.render_widget(status_bar::render(&vm.status), areas.status);
    // Bottom-right corner, right of the key hints.
    if let Some(badge) = status_bar::badge_area(areas.status, &vm.status) {
        frame.render_widget(status_bar::render_badge(&vm.status), badge);
    }
}
