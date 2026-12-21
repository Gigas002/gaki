//! The detail pane for the selected game: an `ID | Name` head, the game's fields in
//! groups (store details, playtime, the installation) and its description, all
//! bottom-aligned so the cover art fills the space above. The pane paints no
//! background, so the art behind it shows between the rows.

use gaki_core::core::utils::format_playtime;
use gaki_core::steam_client::unix_to_ymd;
use gaki_tui_ui::atoms::text::wrap;
use ratatui::layout::Constraint;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Cell, Row, Table};

use crate::app::game::Game;
use crate::ui::theme;
use crate::utils::bytes::convert;
use crate::utils::stateful::Named;

#[cfg(test)]
mod tests;

/// How many wrapped lines of the description to show while collapsed. Pressing
/// `[i]` removes this cap; the available panel height still bounds the row.
const DESC_COLLAPSED_LINES: usize = 6;

/// The label column: the longest label ("Installation", "Last 2 weeks") and a space.
pub const LABEL_WIDTH: u16 = 13;

/// The pane as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Props {
    /// No game is highlighted.
    Empty(String),
    /// The highlighted game.
    Game(GameProps),
}

/// The highlighted game's details.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameProps {
    /// The app ID.
    pub id: String,
    /// The name.
    pub name: String,
    /// Groups of `(label, value)` fields, a blank row before each.
    pub groups: Vec<Vec<(&'static str, String)>>,
    /// The description, if the game has one.
    pub description: Option<Description>,
}

/// The description row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Description {
    /// The text.
    pub text: String,
    /// Shown whole (up to the pane's height) instead of capped.
    pub expanded: bool,
    /// The key that expands or collapses it, as `[key] expand`, when it has one.
    pub hint: Option<String>,
}

/// The pane for `game`; `expand` shows its whole description.
pub fn props(game: Option<&Game>, expand: bool) -> Props {
    let Some(g) = game else {
        return Props::Empty("No game selected".to_string());
    };
    let mut groups = vec![vec![
        ("Homepage", g.homepage.clone()),
        ("Developer", g.get_developer()),
        ("Publisher", g.get_publisher()),
        ("Proton Tier", g.get_proton()),
    ]];
    // Playtime, for games licensed to this account.
    if let Some(total) = g.playtime_minutes {
        let played = |m: u32| {
            if m == 0 {
                "-".to_string()
            } else {
                format_playtime(m)
            }
        };
        let last = g
            .last_played
            .map_or_else(|| "never".to_string(), |t| unix_to_ymd(t as i64));
        groups.push(vec![
            ("Playtime", played(total)),
            (
                "Last 2 weeks",
                played(g.playtime_2weeks_minutes.unwrap_or(0)),
            ),
            ("Last played", last),
        ]);
    }
    if let Some(status) = g.get_status() {
        groups.push(vec![
            ("State", status.state.clone()),
            ("Installation", status.installdir.clone()),
            ("Size", convert(status.size)),
        ]);
    }
    let text = g.get_description();
    let description = (!text.is_empty()).then(|| {
        let key = crate::keymap::key_of(crate::keymap::LibraryAction::Description);
        let what = if expand { "collapse" } else { "expand" };
        Description {
            text,
            expanded: expand,
            hint: (!key.is_empty()).then(|| format!("[{key}] {what}")),
        }
    });
    Props::Game(GameProps {
        id: g.id.to_string(),
        name: g.get_name(),
        groups,
        description,
    })
}

/// An empty, height-1 row used both as a section separator and as top padding.
/// It paints nothing, so the cover art behind it stays visible.
fn blank() -> Row<'static> {
    Row::new(Vec::<Cell>::new())
}

fn field(label: &str, value: String) -> Row<'static> {
    Row::new(vec![
        Cell::from(Span::styled(label.to_string(), theme::label())),
        Cell::from(Span::styled(value, theme::value())),
    ])
}

/// The content rows and their total height. `width` is the value column's, which the
/// description wraps to; `height` (the panel's inside) bounds the description, or
/// `None` measures the natural height.
fn rows(props: &Props, width: u16, height: Option<u16>) -> (Vec<Row<'static>>, u16) {
    let mut content: Vec<Row> = Vec::new();
    let mut content_h = 0u16;
    let mut push = |row: Row<'static>, h: u16| {
        content.push(row);
        content_h += h;
        content_h
    };
    let g = match props {
        Props::Empty(text) => {
            push(
                // Across both columns: the label column alone is too narrow.
                Row::new(vec![
                    Cell::from(Span::styled(text.clone(), theme::value())).column_span(2),
                ]),
                1,
            );
            return (content, content_h);
        }
        Props::Game(g) => g,
    };
    push(
        Row::new(vec![
            Cell::from(Span::styled("ID", theme::label())),
            Cell::from(Span::styled("Name", theme::label())),
        ]),
        1,
    );
    push(
        Row::new(vec![
            Cell::from(Span::styled(g.id.clone(), theme::value())),
            Cell::from(Span::styled(g.name.clone(), theme::value())),
        ]),
        1,
    );
    for group in &g.groups {
        push(blank(), 1);
        for (label, value) in group {
            push(field(label, value.clone()), 1);
        }
    }
    if let Some(d) = &g.description {
        // Table fits whole rows: a six-line description that exceeds the remaining
        // space can disappear entirely. Use the panel budget to show the lines that
        // fit.
        let description_start = push(blank(), 1);
        let mut lines = wrap(&d.text, width.max(1) as usize);
        let available = height
            .map(|h| h.saturating_sub(description_start) as usize)
            .unwrap_or(usize::MAX);
        let limit = if d.expanded {
            available
        } else {
            available.min(DESC_COLLAPSED_LINES)
        };
        if lines.len() > limit {
            lines.truncate(limit);
            if let Some(last) = lines.last_mut() {
                while last.chars().count() >= width.max(1) as usize {
                    last.pop();
                }
                last.push('…');
            }
        }
        // The key hint goes on a second line, under the label, when the description
        // has one; it doesn't fit beside it.
        let mut label = vec![Line::from(Span::styled("Description", theme::label()))];
        if let Some(hint) = &d.hint
            && lines.len() > 1
        {
            label.push(Line::from(Span::styled(hint.clone(), theme::dim())));
        }
        let lines_h = lines.len() as u16;
        let text = Text::from(
            lines
                .into_iter()
                .map(|l| Line::from(Span::styled(l, theme::value())))
                .collect::<Vec<_>>(),
        );
        push(
            Row::new(vec![Cell::from(Text::from(label)), Cell::from(text)]).height(lines_h),
            lines_h,
        );
    }
    (content, content_h)
}

/// The value column's width in a panel whose inside is `inner` wide (the table puts
/// one column of space between label and value).
pub fn value_width(inner: u16) -> u16 {
    inner.saturating_sub(LABEL_WIDTH + 1)
}

/// The rows the content takes from the `ID | Name` head down, with the description
/// wrapped to `width`: the caller sizes the cover art into the space above.
pub fn content_height(props: &Props, width: u16) -> u16 {
    rows(props, width, None).1
}

/// The pane: the content bottom-aligned within the panel's inside `height` (padded
/// from the top), the description wrapped to `width` and capped unless expanded.
pub fn render(props: &Props, width: u16, height: u16) -> Table<'static> {
    let (content, content_h) = rows(props, width, Some(height));
    let pad = height.saturating_sub(content_h);
    let mut all: Vec<Row> = Vec::with_capacity(pad as usize + content.len());
    all.resize_with(pad as usize, blank);
    all.extend(content);
    // No `.style(...)`: the table must not paint a background, so the cover art
    // rendered behind it remains visible between the rows.
    Table::default()
        .rows(all)
        .block(theme::transparent_panel("Detail".to_string()))
        .widths([Constraint::Length(LABEL_WIDTH), Constraint::Fill(1)])
}
