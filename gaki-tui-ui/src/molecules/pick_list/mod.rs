//! A list to pick from: a panel of rows, the highlighted one marked with `▶` and drawn
//! in the selection style; a dimmed message when there are no rows.

use ratatui::text::{Line, Span};
use ratatui::widgets::{List, ListItem};

use crate::atoms::empty_row::empty_list_rows;
use crate::atoms::marker::selection_marker;
use crate::atoms::panel::panel;
use crate::atoms::text::{Seg, span};
use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// One row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Whether it's the highlighted row.
    pub selected: bool,
    /// The row's name, in its own tone unless highlighted.
    pub label: Seg,
    /// What follows the name, in its own tones whether highlighted or not.
    pub rest: Vec<Seg>,
}

/// The list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    /// The panel's title.
    pub title: String,
    /// The rows.
    pub rows: Vec<Row>,
    /// What the list says when it has no rows.
    pub empty: String,
}

/// The list of `props`.
pub fn render(theme: &Theme, props: &Props) -> List<'static> {
    let items: Vec<ListItem<'static>> = if props.rows.is_empty() {
        empty_list_rows(theme, props.empty.clone())
    } else {
        props.rows.iter().map(|row| item(theme, row)).collect()
    };
    List::new(items)
        .block(panel(theme, props.title.clone()))
        .style(theme.styles.base)
}

fn item(theme: &Theme, row: &Row) -> ListItem<'static> {
    let style = if row.selected {
        theme.styles.selection
    } else {
        theme.styles.of(row.label.tone)
    };
    let mut spans = vec![
        Span::styled(selection_marker(row.selected).to_string(), style),
        Span::styled(row.label.text.clone(), style),
    ];
    spans.extend(row.rest.iter().map(|seg| span(theme, seg)));
    ListItem::new(Line::from(spans))
}
