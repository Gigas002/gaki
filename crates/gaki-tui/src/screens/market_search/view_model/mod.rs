//! What the market search says: the query, the search's status, and the results that
//! fit, scrolled to keep the highlighted one in view.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::MarketSearchResult;
use crate::keymap::{MarketSearchAction as Ms, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's lines, for `visible_rows` rows inside its border.
pub fn build(browser: &Browser, visible_rows: usize) -> Props {
    let mut lines = vec![vec![
        Seg::new("Search: ", Tone::Value),
        Seg::new(browser.market_query.clone(), Tone::Accent),
        Seg::new("_", Tone::Cursor),
    ]];
    if !browser.market_search_status.is_empty() {
        lines.push(vec![Seg::new(
            browser.market_search_status.clone(),
            Tone::Status,
        )]);
    }
    lines.push(Vec::new());
    let results = &browser.market_results;
    if results.is_empty() {
        lines.push(vec![Seg::new(
            "Type a query and press [Enter] to search.",
            Tone::Dim,
        )]);
    } else {
        let list_rows = visible_rows.saturating_sub(lines.len()).max(1);
        let index = browser.market_results_index;
        let start = if index >= list_rows {
            index + 1 - list_rows
        } else {
            0
        };
        for (i, r) in results.iter().enumerate().skip(start).take(list_rows) {
            lines.push(row(r, i == index));
        }
    }
    Props {
        title: format!(
            "Market search ({})",
            hints(&[
                ("Enter".to_string(), "search"),
                (key_of(Ms::Price), "price"),
                ("Esc".to_string(), "close"),
            ])
        ),
        lines,
    }
}

/// One result: its name, price, how many are listed, and its game.
fn row(r: &MarketSearchResult, selected: bool) -> Vec<Seg> {
    let mut segs = vec![
        Seg::new(selection_marker(selected), Tone::Accent),
        Seg::new(
            r.display_name(),
            if selected {
                Tone::Selection
            } else {
                Tone::Value
            },
        ),
    ];
    let price = r.price_text();
    if !price.is_empty() {
        segs.push(Seg::new(format!("  {}", price), Tone::Accent));
    }
    if r.sell_listings > 0 {
        segs.push(Seg::new(format!("  x{}", r.sell_listings), Tone::Dim));
    }
    if !r.app_name.is_empty() {
        segs.push(Seg::new(format!("  [{}]", r.app_name), Tone::Dim));
    }
    segs
}
