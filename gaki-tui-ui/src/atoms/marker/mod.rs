//! The selection marker that leads a row of a selectable list.

#[cfg(test)]
mod tests;

/// The `▶ ` selection glyph for the highlighted row, or two spaces otherwise, so every
/// row stays aligned. The list's own styling of the row is the caller's.
pub fn selection_marker(selected: bool) -> &'static str {
    if selected { "▶ " } else { "  " }
}
