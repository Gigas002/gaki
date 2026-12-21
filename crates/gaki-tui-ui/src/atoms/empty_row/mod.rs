//! The row a list shows when it has no entries.

use ratatui::text::{Line, Span};
use ratatui::widgets::ListItem;

use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// The single dimmed row a list shows when it has no entries ("No DLC."), as the
/// one-element `Vec` a [`ratatui::widgets::List`] is built from.
pub fn empty_list_rows(theme: &Theme, message: impl Into<String>) -> Vec<ListItem<'static>> {
    vec![ListItem::new(Line::from(Span::styled(
        message.into(),
        theme.styles.dim,
    )))]
}
