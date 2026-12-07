//! The game list: each visible game's status badge and name, under the filter's
//! title. The highlighted row marquees a name too long for the column; downloading
//! rows pin their percent to the right edge.

use gaki_tui_ui::tokens::Tone;
use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem};

use crate::app::browser::Browser;
use crate::app::game::Game;
use crate::ui::theme;
use crate::utils::stateful::Named;

#[cfg(test)]
mod tests;

/// The list as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// `<filter> (<count>)`.
    pub title: String,
    /// A row per game.
    pub rows: Vec<GameRow>,
    /// The highlighted row, which marquees its name.
    pub selected: Option<usize>,
}

/// One game's row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameRow {
    /// The status badge.
    pub badge: Badge,
    /// The name.
    pub name: String,
    /// Updates and failures stand out; games not installed are muted.
    pub name_tone: Tone,
}

/// What a game's status badge should look like.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Badge {
    /// The glyph.
    pub glyph: &'static str,
    /// Its colour.
    pub tone: Tone,
    /// Short trailing note (e.g. a download percentage or "update").
    pub note: Option<String>,
}

/// Classify a game into a status badge (glyph + colour + optional note).
pub fn badge(game: &Game) -> Badge {
    let status = game.get_status();
    let state = status.as_ref().map(|s| s.state.as_str()).unwrap_or("");

    if state.starts_with("paused") {
        // A paused download: freeze the last-seen percent next to a pause glyph.
        let note = state
            .split_whitespace()
            .find(|t| t.ends_with('%'))
            .map(|p| p.to_string());
        Badge {
            glyph: "⏸",
            tone: Tone::Warning,
            note,
        }
    } else if state.contains("downloading")
        || state.contains("processing")
        || state.contains("verifying")
    {
        // Pull a percentage out of e.g. "downloading 42.0%" if present.
        let note = state
            .split_whitespace()
            .find(|t| t.ends_with('%'))
            .map(|p| p.to_string());
        Badge {
            glyph: "⬇",
            tone: Tone::Link,
            note,
        }
    } else if state.contains("Failed") {
        Badge {
            glyph: "✖",
            tone: Tone::ItemFailed,
            note: Some("failed".to_string()),
        }
    } else if state.contains("update") || game.update_available {
        Badge {
            glyph: "▲",
            tone: Tone::Warning,
            note: Some("update".to_string()),
        }
    } else if game.installed
        || state == "installed"
        || state.contains("Installed")
        || state.contains("ran")
    {
        Badge {
            glyph: "●",
            tone: Tone::Good,
            note: None,
        }
    } else {
        Badge {
            glyph: "○",
            tone: Tone::Dim,
            note: None,
        }
    }
}

/// The list for the library's current view.
pub fn props(browser: &Browser) -> Props {
    let rows = browser
        .visible()
        .iter()
        .map(|game| {
            let badge = badge(game);
            // Muted when not installed ("○"), otherwise installed; updates and
            // failures override based on the badge note.
            let name_tone = if badge.note.as_deref() == Some("update") {
                Tone::ItemUpdate
            } else if badge.note.as_deref() == Some("failed") {
                Tone::ItemFailed
            } else if badge.glyph == "○" {
                Tone::ItemMuted
            } else {
                Tone::ItemInstalled
            };
            GameRow {
                name: game.get_name(),
                badge,
                name_tone,
            }
        })
        .collect();
    Props {
        title: format!("{} ({})", browser.filter.label(), browser.visible_len()),
        rows,
        selected: browser.selected_index(),
    }
}

/// Width of the highlight symbol ("▶ ") the `List` reserves on every row.
const HIGHLIGHT_W: usize = 2;
/// Width of the 1-cell status glyph plus its 1-cell trailing space.
const GLYPH_W: usize = 2;
/// Columns reserved before the game name on each row (highlight symbol + glyph).
const NAME_PREFIX: usize = HIGHLIGHT_W + GLYPH_W;

/// Scroll `name` like a marquee/roadsign banner when it is wider than `budget`
/// columns: the text streams left, separated from its wrapped-around start by a
/// short gap, looping forever. A name that already fits (or a zero budget) is
/// returned unchanged. `tick` is the animation step — each increment shifts the
/// window one column left.
fn marquee(name: &str, budget: usize, tick: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if budget == 0 || chars.len() <= budget {
        return name.to_string();
    }

    // A blank-ish gap separates the tail of the name from its repeat so the loop
    // reads cleanly, like the dark stretch on a scrolling LED sign.
    const GAP: &str = "   •   ";
    let mut cycle = chars;
    cycle.extend(GAP.chars());
    let period = cycle.len();
    let start = tick % period;
    (0..budget).map(|i| cycle[(start + i) % period]).collect()
}

/// Truncate `name` to at most `budget` columns, marking a cut with an ellipsis.
/// Used for non-hovered downloading rows whose name must leave room for the
/// right-aligned percent.
fn clip(name: &str, budget: usize) -> String {
    let chars: Vec<char> = name.chars().collect();
    if budget == 0 {
        return String::new();
    }
    if chars.len() <= budget {
        return name.to_string();
    }
    let mut out: String = chars[..budget - 1].iter().collect();
    out.push('…');
    out
}

/// The list for a pane `width` wide. Only the highlighted row marquees an over-long
/// name, stepped by `marquee_tick` (an animation counter the caller advances a few
/// times a second); the other rows clip theirs so the list stays calm.
pub fn render(props: &Props, width: u16, marquee_tick: usize) -> List<'static> {
    let inner = (width as usize).saturating_sub(2); // minus the block borders
    let styles = &theme::get().styles;
    let items: Vec<ListItem<'static>> = props
        .rows
        .iter()
        .enumerate()
        .map(|(i, row)| {
            let b = &row.badge;
            let is_selected = Some(i) == props.selected;
            let glyph_style = styles.of(b.tone);
            let name_style = styles.of(row.name_tone);

            // Downloading (and paused) rows pin the percent to the right edge so
            // it is always visible — even when this row is not the hovered one —
            // while the name fills the space to its left (marquee'd while
            // hovered).
            if (b.glyph == "⬇" || b.glyph == "⏸")
                && let Some(pct) = b.note.clone()
            {
                let content_w = inner.saturating_sub(HIGHLIGHT_W);
                let pct_w = pct.chars().count();
                // Leave room for "<glyph><space><name><gap><pct>".
                let name_budget = content_w.saturating_sub(GLYPH_W + pct_w + 1);
                let name = if is_selected {
                    marquee(&row.name, name_budget, marquee_tick)
                } else {
                    clip(&row.name, name_budget)
                };
                let pad = content_w.saturating_sub(GLYPH_W + name.chars().count() + pct_w);
                return ListItem::new(Line::from(vec![
                    Span::styled(b.glyph.to_string(), glyph_style),
                    Span::raw(" ".to_string()),
                    Span::styled(name, name_style),
                    Span::raw(" ".repeat(pad)),
                    Span::styled(pct, theme::dim()),
                ]));
            }

            // Reserve the trailing note's width ("  {note}") so the marquee never
            // shoves it off the row.
            let note_w = b
                .note
                .as_deref()
                .map(|n| n.chars().count() + 2)
                .unwrap_or(0);
            // Only the hovered (highlighted) row marquees an over-long name; the
            // rest render normally and let the `List` clip them at the column
            // edge, keeping the list calm.
            let name = if is_selected {
                let budget = inner.saturating_sub(NAME_PREFIX + note_w);
                marquee(&row.name, budget, marquee_tick)
            } else {
                row.name.clone()
            };
            let mut spans: Vec<Span<'static>> = vec![
                Span::styled(b.glyph.to_string(), glyph_style),
                Span::raw(" ".to_string()),
                Span::styled(name, name_style),
            ];
            if let Some(note) = &b.note {
                spans.push(Span::styled(format!("  {}", note), theme::dim()));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();

    List::new(items)
        .block(theme::panel(props.title.clone()))
        .highlight_style(theme::selection())
        .highlight_symbol(theme::get().widgets.highlight_symbol.as_str())
}
