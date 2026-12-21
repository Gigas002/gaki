//! Panels: a bordered, titled block in the theme's look.

use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders};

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
