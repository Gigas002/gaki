//! What the Steam Store overlay says: the sections in the title (the shown one in
//! brackets), the shown section's rows under a header, or why there are none, and the
//! footer (the wishlist question, the search prompt, or the status and keys).

use gaki_core::steam_client::{StoreEvent, unix_to_ymd};
use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::list_panel::{Item, Props};
use gaki_tui_ui::tokens::Tone;

use super::{GameRow, ShopSection, ShopView, scope_label};
use crate::app::browser::job::Load;
use crate::keymap::{OverlayAction as O, SteamStoreAction as Sh, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay.
pub fn build(view: &ShopView) -> Props {
    let mut title = String::from("Steam Store ·");
    for section in view.sections() {
        let label = view.section_label(section);
        if section == view.section {
            title.push_str(&format!(" [{label}]"));
        } else {
            title.push_str(&format!(" {label}"));
        }
    }
    let (rows, selected) = rows(view);
    Props {
        title,
        rows: rows.into_iter().map(Item::from).collect(),
        selected,
        footer: footer(view),
    }
}

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn rows(view: &ShopView) -> (Vec<Vec<Seg>>, Option<usize>) {
    let mut header: Vec<Vec<Seg>> = Vec::new();
    let state = match view.section {
        ShopSection::Search => {
            if view.query.is_empty() {
                return (vec![dim("Type a title and press Enter.")], None);
            }
            header.push(dim(format!("Results for “{}”", view.query)));
            view.search.as_ref().map(load_state)
        }
        ShopSection::Deals => {
            header.push(dim(format!(
                "Showing {} ({})",
                scope_label(view.deals_scope),
                hints(&[(key_of(Sh::NextDeals), "next list")])
            )));
            view.deals.as_ref().map(load_state)
        }
        ShopSection::Events => view.events.as_ref().map(load_state),
        ShopSection::Wishlist => view.wishlist.as_ref().map(load_state),
        ShopSection::Friend => view
            .friend
            .as_ref()
            .and_then(|f| f.load.as_ref())
            .map(load_state),
    };
    match state {
        None | Some(State::Loading) => {
            header.push(dim("Loading…"));
            return (header, None);
        }
        Some(State::Failed(e)) => {
            header.push(dim(format!("Couldn't load: {e}")));
            return (header, None);
        }
        Some(State::Ready) => {}
    }

    let offset = header.len();
    let body: Vec<Vec<Seg>> = if view.section == ShopSection::Events {
        let events = view
            .events
            .as_ref()
            .and_then(Load::ready)
            .map(Vec::as_slice)
            .unwrap_or_default();
        events
            .iter()
            .enumerate()
            .map(|(i, e)| event_row(e, i == view.selected))
            .collect()
    } else {
        view.game_rows()
            .iter()
            .enumerate()
            .map(|(i, r)| game_row(r, i == view.selected))
            .collect()
    };
    if body.is_empty() {
        let message = match view.section {
            ShopSection::Wishlist => "Your wishlist is empty.".to_string(),
            ShopSection::Friend => format!("{} is empty.", view.section_label(view.section)),
            ShopSection::Search => "No matches.".to_string(),
            ShopSection::Deals => "No deals listed.".to_string(),
            ShopSection::Events => "No sales or events right now.".to_string(),
        };
        header.push(dim(message));
        return (header, None);
    }
    let selected = Some(offset + view.selected);
    header.extend(body);
    (header, selected)
}

enum State {
    Loading,
    Failed(String),
    Ready,
}

fn load_state<T>(load: &Load<T>) -> State {
    match load {
        Load::Loading(_) => State::Loading,
        Load::Failed(e) => State::Failed(e.clone()),
        Load::Ready(_) => State::Ready,
    }
}

fn row_tone(selected: bool) -> Tone {
    if selected {
        Tone::Selection
    } else {
        Tone::Value
    }
}

fn game_row(row: &GameRow, selected: bool) -> Vec<Seg> {
    let tone = row_tone(selected);
    let price = if row.is_free {
        "Free".to_string()
    } else {
        row.price.clone().unwrap_or_else(|| "—".to_string())
    };
    let mut segs = vec![
        Seg::new(selection_marker(selected), tone),
        Seg::new(format!("{:<9}", row.app_id), Tone::Dim),
        Seg::new(row.name.clone(), tone),
        Seg::new(format!("  {price}"), Tone::Accent),
    ];
    if row.discount_pct > 0 {
        segs.push(Seg::new(format!(" -{}%", row.discount_pct), Tone::Good));
    }
    if let Some(review) = &row.review {
        segs.push(Seg::new(format!("  {review}"), Tone::Dim));
    }
    segs
}

fn event_row(event: &StoreEvent, selected: bool) -> Vec<Seg> {
    let tone = row_tone(selected);
    let mut segs = vec![
        Seg::new(selection_marker(selected), tone),
        Seg::new(event.title.clone(), tone),
    ];
    if !event.kind.is_empty() {
        segs.push(Seg::new(format!("  {}", event.kind), Tone::Dim));
    }
    if event.start > 0 || event.end > 0 {
        segs.push(Seg::new(
            format!(
                "  {} – {}",
                unix_to_ymd(event.start as i64),
                unix_to_ymd(event.end as i64)
            ),
            Tone::Dim,
        ));
    }
    if !event.associated_name.is_empty() {
        segs.push(Seg::new(
            format!("  {}", event.associated_name),
            Tone::Accent,
        ));
    }
    segs
}

fn footer(view: &ShopView) -> Vec<Vec<Seg>> {
    if let Some(change) = &view.confirm {
        let question = if change.add {
            format!("Add {} to your wishlist?", change.name)
        } else {
            format!("Remove {} from your wishlist?", change.name)
        };
        return vec![
            vec![Seg::new(question, Tone::Warning)],
            dim("[y] yes  [n] no"),
        ];
    }
    if let Some(text) = &view.search_input {
        return vec![
            vec![
                Seg::new("Search: ", Tone::Label),
                Seg::new(text.clone(), Tone::Accent),
                Seg::new("_", Tone::Key),
            ],
            dim("Enter search · Esc cancel · Tab next section"),
        ];
    }
    let mut lines = Vec::new();
    if !view.status.is_empty() {
        lines.push(vec![Seg::new(view.status.clone(), Tone::Warning)]);
    }
    let mut parts = vec![(key_of(O::NextTab), "section")];
    match view.section {
        ShopSection::Search => parts.push((key_of(Sh::Search), "search")),
        ShopSection::Deals => parts.push((key_of(Sh::NextDeals), "next list")),
        _ => {}
    }
    if view.section != ShopSection::Events {
        parts.push((key_of(Sh::Details), "details"));
        parts.push((key_of(Sh::Wishlist), "wishlist"));
        parts.push((key_of(Sh::StorePage), "store page"));
    }
    parts.push((key_of(Sh::Reload), "reload"));
    parts.push(("Esc".to_string(), "close"));
    lines.push(dim(hints(&parts)));
    lines
}
