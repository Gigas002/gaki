//! A yes/no confirmation: the question over `[y] confirm   [n] cancel`, centred in a
//! danger panel.

use ratatui::layout::Alignment;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::Paragraph;

use crate::atoms::panel::danger_panel;
use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// The dialog asking `question`.
pub fn render(theme: &Theme, question: &str) -> Paragraph<'static> {
    let s = &theme.styles;
    let lines = vec![
        Line::from(Span::styled(question.to_string(), s.value)),
        Line::from(""),
        Line::from(vec![
            Span::styled("[y]", s.key),
            Span::styled(" confirm   ", s.dim),
            Span::styled("[n]", s.key),
            Span::styled(" cancel", s.dim),
        ]),
    ];
    Paragraph::new(Text::from(lines))
        .block(danger_panel(theme, "Confirm".to_string()))
        .style(s.base)
        .alignment(Alignment::Center)
}
