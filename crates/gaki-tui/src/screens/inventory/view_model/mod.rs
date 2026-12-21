//! What the inventory overlay says: the count in the title and a row per stack from
//! the scroll position on.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::InventoryItem;

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    let items = &browser.inventory;
    let title = format!("Inventory ({})", items.len());
    if items.is_empty() {
        return Props {
            title,
            lines: vec![vec![Seg::new("No inventory items.", Tone::Plain)]],
        };
    }
    let lines = items.iter().skip(browser.inv_scroll).map(row).collect();
    Props { title, lines }
}

/// One stack: its name, how many when more than one, and its type when known.
fn row(item: &InventoryItem) -> Vec<Seg> {
    let mut segs = vec![Seg::new(item.display_name(), Tone::Value)];
    if item.amount > 1 {
        segs.push(Seg::new(format!(" x{}", item.amount), Tone::Accent));
    }
    if !item.item_type.is_empty() {
        segs.push(Seg::new(format!(" ({})", item.item_type), Tone::Dim));
    }
    segs
}
