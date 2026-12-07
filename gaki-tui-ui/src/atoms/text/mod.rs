//! Text as a view model says it: pieces with a [`Tone`] each, drawn in the theme's
//! style of that name.

use ratatui::text::{Line, Span};

use crate::tokens::{Theme, Tone};

#[cfg(test)]
mod tests;

/// A piece of text and how it reads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seg {
    /// The text.
    pub text: String,
    /// The style it's drawn in.
    pub tone: Tone,
}

impl Seg {
    /// `text` in `tone`.
    pub fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

/// One line of `segs`, each in its tone's style.
pub fn line(theme: &Theme, segs: &[Seg]) -> Line<'static> {
    Line::from(
        segs.iter()
            .map(|s| span(theme, s))
            .collect::<Vec<Span<'static>>>(),
    )
}

/// One piece as a styled span; a [`Tone::Plain`] piece is a raw span.
pub fn span(theme: &Theme, seg: &Seg) -> Span<'static> {
    match seg.tone {
        Tone::Plain => Span::raw(seg.text.clone()),
        tone => Span::styled(seg.text.clone(), theme.styles.of(tone)),
    }
}

/// Word-wrap `text` to `width` columns, keeping its line breaks. A word longer than
/// `width` overflows its line; a zero `width` leaves the text whole.
pub fn wrap(text: &str, width: usize) -> Vec<String> {
    if width == 0 {
        return vec![text.to_string()];
    }
    let mut lines = Vec::new();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut col = 0usize;
        for word in paragraph.split_whitespace() {
            let wlen = word.chars().count();
            if col == 0 {
                line.push_str(word);
                col = wlen;
            } else if col + 1 + wlen <= width {
                line.push(' ');
                line.push_str(word);
                col += 1 + wlen;
            } else {
                lines.push(std::mem::take(&mut line));
                line.push_str(word);
                col = wlen;
            }
        }
        lines.push(line);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}
