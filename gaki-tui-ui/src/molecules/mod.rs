//! Pieces built from atoms: a paragraph in a panel, and the one-line prompt.

use ratatui::layout::Alignment;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::Paragraph;

use crate::atoms::panel;
use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// A [`Paragraph`] in a standard [`panel`] over the panel fill: the frame of the
/// scrollable list overlays (achievements, depots, inventory, the market, …).
/// `content` is anything that becomes a [`Text`]: rows, one styled span, a plain line.
pub fn paneled_paragraph(
    theme: &Theme,
    content: impl Into<Text<'static>>,
    title: String,
) -> Paragraph<'static> {
    Paragraph::new(content)
        .block(panel(theme, title))
        .style(theme.styles.base)
}

/// A one-line text entry in a panel titled `title`: the `label`, the typed `value`
/// with a caret, and a `status` line under them when there is one.
pub fn prompt_overlay(
    theme: &Theme,
    label: &str,
    value: &str,
    status: &str,
    title: &str,
) -> Paragraph<'static> {
    let s = &theme.styles;
    let mut lines: Vec<Line<'static>> = vec![
        Line::from(Span::styled(label.to_string(), s.value)),
        Line::from(vec![
            Span::styled(value.to_string(), s.accent),
            Span::styled("_".to_string(), s.cursor),
        ]),
    ];
    if !status.is_empty() {
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(status.to_string(), s.status)));
    }
    Paragraph::new(Text::from(lines))
        .block(panel(theme, title.to_string()))
        .style(s.base)
        .alignment(Alignment::Left)
}
