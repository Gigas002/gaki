//! A list with a fuzzy search over its items' names.

use fuzzy_matcher::FuzzyMatcher;
use fuzzy_matcher::skim::SkimMatcherV2;
use ratatui::widgets::ListState;

/// An item a [`StatefulList`] can show.
pub trait Named {
    /// The name the search matches and the list shows.
    fn get_name(&self) -> String;
    /// Whether the list shows it at all.
    fn is_valid(&self) -> bool;
}

/// A list with a highlight and a fuzzy search.
#[derive(Clone)]
pub struct StatefulList<T> {
    /// The highlight.
    pub state: ListState,
    /// Every item.
    pub items: Vec<T>,
    /// The search.
    pub query: String,
}

impl<T: Named> StatefulList<T> {
    /// An empty list.
    pub fn new() -> StatefulList<T> {
        StatefulList {
            state: ListState::default(),
            items: Vec::new(),
            query: "".to_string(),
        }
    }

    /// A list of `items`, nothing highlighted.
    pub fn with_items(items: Vec<T>) -> StatefulList<T> {
        StatefulList {
            state: ListState::default(),
            items,
            query: "".to_string(),
        }
    }

    /// Whether the list has no items.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The highlighted item, among those shown.
    pub fn selected(&self) -> Option<&T> {
        // `activated()` is re-filtered by the live `query`, so the stored index
        // can outrun the visible list (e.g. the query grew after a selection was
        // made). Treat an out-of-range index as "no selection" rather than
        // panicking — `next`/`previous` keep it in range in the common path, and
        // this stays safe if a future caller drives selection differently.
        let i = self.state.selected()?;
        self.activated().get(i).copied()
    }

    /// The items shown: valid, and matching the search.
    pub fn activated(&self) -> Vec<&T> {
        let matcher = SkimMatcherV2::default();
        self.items
            .iter()
            .filter(|nameable| {
                matcher
                    .fuzzy_match(&nameable.get_name(), &self.query)
                    .is_some()
            })
            .filter(|nameable| nameable.is_valid())
            .collect::<Vec<_>>()
    }

    /// Highlight the first item shown, if any.
    pub fn restart(&mut self) {
        if self.activated().is_empty() {
            self.state.select(None);
        } else {
            self.state.select(Some(0));
        }
    }

    /// Highlight the next item shown, wrapping around.
    pub fn next(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i >= self.activated().len() - 1 {
                    Some(0)
                } else {
                    Some(i + 1)
                }
            }
            None => {
                if !self.activated().is_empty() {
                    Some(0)
                } else {
                    None
                }
            }
        };
        self.state.select(i);
    }

    /// Highlight the previous item shown, wrapping around.
    pub fn previous(&mut self) {
        let i = match self.state.selected() {
            Some(i) => {
                if i == 0 {
                    Some(self.activated().len() - 1)
                } else {
                    Some(i - 1)
                }
            }
            None => {
                if !self.activated().is_empty() {
                    Some(0)
                } else {
                    None
                }
            }
        };
        self.state.select(i);
    }
    /// Clear the highlight.
    pub fn unselect(&mut self) {
        self.state.select(None);
    }
}

impl<T: Named> Default for StatefulList<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;
