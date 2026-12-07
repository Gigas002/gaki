//! A list in a panel over a footer: the list scrolls to keep the selected row in view,
//! the footer (a blank line, then its lines) sits at the bottom.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Line;
use ratatui::widgets::{List, ListItem, ListState, Paragraph};

use crate::atoms::panel::panel;
use crate::atoms::text::{Seg, line};
use crate::tokens::Theme;

#[cfg(test)]
mod tests;

/// One row of the list: one or more lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// The lines, each of toned pieces.
    pub lines: Vec<Vec<Seg>>,
}

impl From<Vec<Seg>> for Item {
    fn from(line: Vec<Seg>) -> Self {
        Self { lines: vec![line] }
    }
}

/// The list and its footer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Props {
    /// The panel's title.
    pub title: String,
    /// The rows.
    pub rows: Vec<Item>,
    /// The row to keep in view, if any.
    pub selected: Option<usize>,
    /// The footer's lines.
    pub footer: Vec<Vec<Seg>>,
}

/// Draw `props` into `area`.
pub fn draw(frame: &mut Frame, area: Rect, theme: &Theme, props: &Props) {
    let block = panel(theme, props.title.clone());
    let inner = block.inner(area);
    frame.render_widget(
        Paragraph::new("").block(block).style(theme.styles.base),
        area,
    );
    let [list_area, footer_area] = Layout::vertical([
        Constraint::Min(1),
        Constraint::Length(props.footer.len() as u16 + 1),
    ])
    .areas(inner);
    let items: Vec<ListItem<'static>> = props
        .rows
        .iter()
        .map(|item| {
            ListItem::new(
                item.lines
                    .iter()
                    .map(|segs| line(theme, segs))
                    .collect::<Vec<Line<'static>>>(),
            )
        })
        .collect();
    let mut state = ListState::default().with_selected(props.selected);
    frame.render_stateful_widget(
        List::new(items).style(theme.styles.base),
        list_area,
        &mut state,
    );
    let mut footer: Vec<Line<'static>> = vec![Line::from("")];
    footer.extend(props.footer.iter().map(|segs| line(theme, segs)));
    frame.render_widget(Paragraph::new(footer).style(theme.styles.base), footer_area);
}
