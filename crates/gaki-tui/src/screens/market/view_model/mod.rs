//! What the market listings overlay says: the count in the title and a row per
//! listing from the scroll position on.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::MarketListing;

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    let items = &browser.market;
    let title = format!("Market listings ({})", items.len());
    if items.is_empty() {
        return Props {
            title,
            lines: vec![vec![Seg::new("No active listings.", Tone::Plain)]],
        };
    }
    let lines = items.iter().skip(browser.market_scroll).map(row).collect();
    Props { title, lines }
}

/// One listing: the item, its price, how many when more than one, and its kind.
fn row(m: &MarketListing) -> Vec<Seg> {
    let mut segs = vec![
        Seg::new(m.name.clone(), Tone::Value),
        Seg::new(format!("  {}", m.price_text()), Tone::Accent),
    ];
    if m.quantity > 1 {
        segs.push(Seg::new(format!(" x{}", m.quantity), Tone::Dim));
    }
    segs.push(Seg::new(format!("  [{}]", m.kind), Tone::Dim));
    segs
}
