//! The smallest pieces of the look: panels, the selection marker, an empty list's row,
//! a centred area.

use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, ListItem};

use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// A standard panel: the theme's border, a titled header and the panel fill.
/// The title is owned so the block is `'static`.
pub fn panel(theme: &Theme, title: String) -> Block<'static> {
    bordered(
        theme,
        theme.styles.border,
        Span::styled(title, theme.styles.title),
    )
    .style(theme.styles.base)
}

/// A confirmation dialog's panel: [`panel`] in the danger colours.
pub fn danger_panel(theme: &Theme, title: String) -> Block<'static> {
    bordered(
        theme,
        theme.styles.danger_border,
        Span::styled(title, theme.styles.danger_title),
    )
    .style(theme.styles.base)
}

/// A panel with no fill, so what's drawn under it (the artwork) shows.
pub fn transparent_panel(theme: &Theme, title: String) -> Block<'static> {
    bordered(
        theme,
        theme.styles.border,
        Span::styled(title, theme.styles.title),
    )
}

fn bordered(theme: &Theme, border: Style, title: Span<'static>) -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(theme.widgets.border_type)
        .border_style(border)
        .title(Line::from(title))
}

/// The leading marker for a row in a selectable list: the `▶ ` selection glyph for
/// the highlighted row, or two spaces otherwise, so every row stays aligned. The
/// list's own styling of the row is the caller's.
pub fn selection_marker(selected: bool) -> &'static str {
    if selected { "▶ " } else { "  " }
}

/// The single dimmed row a list shows when it has no entries ("No DLC."), as the
/// one-element `Vec` a [`ratatui::widgets::List`] is built from.
pub fn empty_list_rows(theme: &Theme, message: impl Into<String>) -> Vec<ListItem<'static>> {
    vec![ListItem::new(Line::from(Span::styled(
        message.into(),
        theme.styles.dim,
    )))]
}

/// A rectangle centred within `area`, sized as a percentage of it: where a modal
/// overlay goes.
pub fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}
