//! The top bar's tab boxes: the library filter tabs (All / Installed / Updates /
//! Favourites) and the Friends & Chat tab, which swaps the main list for the Friends
//! panel. Each box highlights its selected tab only while its section is the active
//! view.

use ratatui::text::{Line, Span};
use ratatui::widgets::Tabs;

use crate::app::browser::{Browser, Filter, View};
use crate::ui::theme;

#[cfg(test)]
mod tests;

/// A box of tabs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Props {
    /// The box's headline.
    pub title: String,
    /// The tabs' labels.
    pub labels: Vec<String>,
    /// The selected tab.
    pub selected: usize,
    /// Whether this section is the active view.
    pub active: bool,
}

/// The library filter tabs.
pub fn library(browser: &Browser) -> Props {
    Props {
        title: "Library".to_string(),
        labels: Filter::TABS.iter().map(|f| f.label().to_string()).collect(),
        selected: browser.filter.index(),
        active: browser.view == View::Library,
    }
}

/// The Friends & Chat tab.
#[cfg(feature = "social")]
pub fn friends(browser: &Browser) -> Props {
    Props {
        title: "Friends, Chat".to_string(),
        labels: vec!["Friends".to_string()],
        selected: 0,
        active: browser.view == View::Friends,
    }
}

/// The tabs in their box. An inactive section's labels are all dimmed: tui's `Tabs`
/// styles only the selected tab, so each label carries the dim style itself.
pub fn render(props: &Props) -> Tabs<'static> {
    let titles: Vec<Line<'static>> = props
        .labels
        .iter()
        .map(|label| {
            Line::from(if props.active {
                Span::raw(label.clone())
            } else {
                Span::styled(label.clone(), theme::tab_inactive())
            })
        })
        .collect();
    Tabs::new(titles)
        .select(props.selected)
        .highlight_style(if props.active {
            theme::tab_active()
        } else {
            theme::tab_inactive()
        })
        .style(theme::tab_inactive())
        .divider(Span::styled("│".to_string(), theme::dim()))
        .block(theme::panel(props.title.clone()))
}
