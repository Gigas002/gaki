//! Text in a standard panel: the frame of the scrollable list overlays (achievements,
//! the inventory, the market, launch options, …).

use ratatui::text::{Line, Text};
use ratatui::widgets::Paragraph;

use crate::atoms::panel::panel;
use crate::atoms::text::{Seg, line};
use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// A [`Paragraph`] in a standard panel over the panel fill. `content` is anything that
/// becomes a [`Text`]: rows, one styled span, a plain line.
pub fn paneled_paragraph(
    theme: &Theme,
    content: impl Into<Text<'static>>,
    title: String,
) -> Paragraph<'static> {
    Paragraph::new(content)
        .block(panel(theme, title))
        .style(theme.styles.base)
}

/// Rows of text under a title.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    /// The panel's title.
    pub title: String,
    /// The rows, each of toned pieces.
    pub lines: Vec<Vec<Seg>>,
}

/// [`paneled_paragraph`] of `lines`, each a row of toned pieces.
pub fn text_panel(theme: &Theme, title: String, lines: &[Vec<Seg>]) -> Paragraph<'static> {
    let lines: Vec<Line<'static>> = lines.iter().map(|segs| line(theme, segs)).collect();
    paneled_paragraph(theme, lines, title)
}

/// [`text_panel`] of `props`.
pub fn render(theme: &Theme, props: &Props) -> Paragraph<'static> {
    text_panel(theme, props.title.clone(), &props.lines)
}
