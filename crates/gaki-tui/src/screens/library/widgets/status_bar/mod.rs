//! The footer status bar: a status line (a notice, the query, the counts, the sort
//! and the account) over the key hints for the current view, with the version badge
//! in a corner where it fits.

use gaki_tui_ui::atoms::text::{Seg, line};
use gaki_tui_ui::tokens::Tone;
use ratatui::layout::{Alignment, Rect};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::Paragraph;

use crate::app::browser::Browser;
use crate::keymap::{self, LibraryAction as A};
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// The status bar as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The first line's pieces.
    pub status: Vec<Seg>,
    /// The second line: each hint's `[key]` and description.
    pub hints: Vec<(String, &'static str)>,
    /// The version badge's text.
    pub badge: String,
}

/// A dim "  ·  " separator.
fn sep() -> Seg {
    Seg::new("  ·  ", Tone::Dim)
}

/// The footer's key hints (line 2): the action whose first key is shown
/// (`None` for the fixed `?`), and its description.
const HINTS: &[(Option<A>, &str)] = &[
    (Some(A::Filter), " filter  "),
    (Some(A::NextTab), " view  "),
    (Some(A::Sort), " sort  "),
    (Some(A::ActionsMenu), " actions  "),
    #[cfg(feature = "install")]
    (Some(A::Install), " install  "),
    (Some(A::Favourite), " fav  "),
    (Some(A::Reload), " refresh  "),
    (None, " help  "),
    (Some(A::Quit), " quit"),
];

/// The Friends tab's hints, like [`HINTS`].
#[cfg(feature = "social")]
const FRIENDS_HINTS: &[(keymap::FriendsAction, &str)] = {
    use keymap::FriendsAction as F;
    &[
        (F::Chat, " chat  "),
        (F::ChatWindow, " window  "),
        (F::Add, " add  "),
        (F::Profile, " profile  "),
        (F::Wishlist, " wishlist  "),
        (F::Remove, " remove  "),
    ]
};

/// The status bar for `browser`; `account` is the signed-in name.
pub fn props(browser: &Browser, account: Option<&str>) -> Props {
    Props {
        status: status_line(browser, account),
        hints: hints(browser),
        badge: format!("gaki-tui v{}", env!("CARGO_PKG_VERSION")),
    }
}

/// The hints for the current view as `([key], description)`, from the live
/// keymap. An action with no key is left out.
fn hints(browser: &Browser) -> Vec<(String, &'static str)> {
    let map = keymap::get();
    let hint = |key: String, desc| (!key.is_empty()).then(|| (format!("[{key}]"), desc));
    #[cfg(feature = "social")]
    if browser.view == crate::app::browser::View::Friends {
        let mut out: Vec<_> = FRIENDS_HINTS
            .iter()
            .filter_map(|&(action, desc)| hint(map.first(action), desc))
            .collect();
        out.extend(hint(map.first(A::NextTab), " view  "));
        out.extend(hint("?".to_string(), " help  "));
        out.extend(hint(map.first(A::Quit), " quit"));
        return out;
    }
    #[cfg(not(feature = "social"))]
    let _ = browser;
    HINTS
        .iter()
        .filter_map(|&(action, desc)| {
            let key = match action {
                Some(action) => map.first(action),
                None => "?".to_string(),
            };
            hint(key, desc)
        })
        .collect()
}

/// The footer's first line: notices, the filter, counts, sort and account.
fn status_line(browser: &Browser, account: Option<&str>) -> Vec<Seg> {
    let c = browser.counts();
    let mut line1: Vec<Seg> = Vec::new();

    // A transient notice (e.g. a failed action) takes the front of the line in
    // the warning colour until the next keypress clears it.
    if let Some(notice) = &browser.notice {
        line1.push(Seg::new(notice.clone(), Tone::Warning));
        line1.push(sep());
    }

    // Live query, shown prominently when filtering or a query is present.
    if browser.filtering || !browser.query.is_empty() {
        let mut q = format!("/{}", browser.query);
        if browser.filtering {
            q.push('▏');
        }
        line1.push(Seg::new(q, Tone::Accent));
        line1.push(sep());
    }

    line1.push(Seg::new(
        format!("{}/{} shown", c.visible, c.total),
        Tone::Value,
    ));
    line1.push(sep());
    line1.push(Seg::new(format!("● {} installed", c.installed), Tone::Good));
    line1.push(sep());
    let updates = if c.checking_updates {
        format!("▲ {} updates (checking…)", c.updates)
    } else {
        format!("▲ {} updates", c.updates)
    };
    line1.push(Seg::new(updates, Tone::Warning));
    if c.downloading > 0 {
        line1.push(sep());
        line1.push(Seg::new(
            format!("⬇ {} downloading", c.downloading),
            Tone::Link,
        ));
    }
    line1.push(sep());
    line1.push(Seg::new(
        format!("sort: {}", browser.sort.label()),
        Tone::Dim,
    ));
    if let Some(a) = account {
        line1.push(sep());
        line1.push(Seg::new(format!("steam: {}", a), Tone::Accent));
    }
    line1
}

/// The status bar (a borderless two-line footer).
pub fn render(props: &Props) -> Paragraph<'static> {
    let mut hints: Vec<Span<'static>> = Vec::new();
    for (cap, desc) in &props.hints {
        hints.push(Span::styled(cap.clone(), theme::key()));
        hints.push(Span::styled(desc.to_string(), theme::dim()));
    }
    let text = Text::from(vec![line(theme::get(), &props.status), Line::from(hints)]);
    Paragraph::new(text).style(theme::base())
}

/// Where the version badge fits in a footer `area`: the bottom row when the key hints
/// leave room for it, else the top row when the status line does, else nowhere
/// (`None`): it never covers either.
pub fn badge_area(area: Rect, props: &Props) -> Option<Rect> {
    let hints: usize = props
        .hints
        .iter()
        .map(|(k, d)| k.chars().count() + d.chars().count())
        .sum();
    let badge = props.badge.chars().count();
    let width = usize::from(area.width);
    let row = |y| Rect {
        y,
        height: 1,
        ..area
    };
    if area.height > 1 && width >= hints + badge + 2 {
        Some(row(area.y + area.height - 1))
    } else if area.height > 0 && width >= line(theme::get(), &props.status).width() + badge + 2 {
        Some(row(area.y))
    } else {
        None
    }
}

/// The version badge, right-aligned in dim text.
pub fn render_badge(props: &Props) -> Paragraph<'static> {
    Paragraph::new(Line::from(Span::styled(props.badge.clone(), theme::dim())))
        .alignment(Alignment::Right)
}
