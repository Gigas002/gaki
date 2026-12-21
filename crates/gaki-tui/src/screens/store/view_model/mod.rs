//! What the Store overlay says: the section bar, the shown section's body (price per
//! region, players, news, reviews with your own on top, similar games) or the review
//! composer, and the footer (status, question, prompt or keys).

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use gaki_app::store::{Listing, OwnReview, Prices, ReviewDraft};
use gaki_core::steam_client::unix_to_ymd;
use gaki_core::web::discovery::{NewsItem, ReviewPage};

use super::{ReviewComposer, Section, StoreView};
use crate::app::browser::job::Load;
use crate::keymap::{
    OverlayAction as O, ReviewAction as Rv, StoreAction as St, hints, key_of, pair,
};

#[cfg(test)]
mod tests;

/// The overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreVm {
    /// The panel's title.
    pub title: String,
    /// The section bar.
    pub sections: Vec<Seg>,
    /// The shown section's body, wrapped.
    pub body: Vec<Vec<Seg>>,
    /// The footer's two lines.
    pub footer: Vec<Vec<Seg>>,
    /// How far the body is scrolled.
    pub scroll: u16,
    /// Whether the review composer is open (the body then follows its end).
    pub composing: bool,
}

/// The overlay for `view`.
pub fn build(view: &StoreView) -> StoreVm {
    StoreVm {
        title: format!("Store · {}", view.name),
        sections: section_bar(view.section),
        body: body_lines(view),
        footer: footer_lines(view),
        scroll: view.scroll,
        composing: view.composer.is_some(),
    }
}

fn section_bar(current: Section) -> Vec<Seg> {
    let mut spans = Vec::new();
    for section in Section::ALL {
        let label = format!(" {} ", section.label());
        spans.push(if section == current {
            Seg::new(label, Tone::Selection)
        } else {
            Seg::new(label, Tone::Dim)
        });
        spans.push(Seg::new(" ", Tone::Plain));
    }
    spans
}

fn footer_lines(view: &StoreView) -> Vec<Vec<Seg>> {
    let status = || {
        if view.review_status.is_empty() {
            Vec::new()
        } else {
            vec![Seg::new(view.review_status.clone(), Tone::Accent)]
        }
    };
    if let Some(composer) = &view.composer {
        if view.posting.is_some() {
            return vec![status(), dim("Posting…")];
        }
        if composer.confirming {
            let what = if composer.replaces {
                "Replace your review on Steam"
            } else {
                "Post this review to Steam"
            };
            return vec![
                warn(format!(
                    "{what} ({})?",
                    if composer.draft.is_public {
                        "public"
                    } else {
                        "friends only"
                    }
                )),
                dim("[y] yes  [n] no"),
            ];
        }
        return vec![
            status(),
            dim(hints(&[
                (key_of(Rv::Post), "post"),
                (key_of(Rv::Verdict), "verdict"),
                (key_of(Rv::Visibility), "public"),
                (key_of(Rv::Free), "free"),
                (key_of(Rv::Comments), "comments"),
                ("Esc".to_string(), "discard"),
            ])),
        ];
    }
    if let Some(text) = &view.regions_input {
        return vec![
            vec![
                Seg::new("Regions: ".to_string(), Tone::Label),
                Seg::new(text.clone(), Tone::Accent),
                Seg::new("_".to_string(), Tone::Key),
            ],
            dim("two-letter codes, e.g. US,DE,JP (empty: your own) · Enter load · Esc cancel"),
        ];
    }
    let mut parts = vec![
        (pair(O::NextTab, O::PreviousTab), "section"),
        (pair(O::Down, O::Up), "scroll"),
    ];
    if view.section == Section::Price {
        parts.push((key_of(St::Regions), "regions"));
    }
    if view.section == Section::Reviews {
        parts.push((key_of(St::WriteReview), "write your review"));
    }
    parts.push(("Esc".to_string(), "close"));
    vec![status(), dim(hints(&parts))]
}

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text.into(), Tone::Dim)]
}

fn warn(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text.into(), Tone::Warning)]
}

/// The body of a section in its load state.
fn loaded<T>(
    load: Option<&Load<T>>,
    what: &str,
    build: impl Fn(&T) -> Vec<Vec<Seg>>,
) -> Vec<Vec<Seg>> {
    match load {
        None | Some(Load::Loading(_)) => vec![dim(format!("Loading {what}…"))],
        Some(Load::Failed(e)) => vec![warn(format!("Couldn't load {what}: {e}"))],
        Some(Load::Ready(value)) => build(value),
    }
}

fn body_lines(view: &StoreView) -> Vec<Vec<Seg>> {
    match view.section {
        Section::Price => loaded(view.price.as_ref(), "prices", price_lines),
        Section::Players => loaded(view.players.as_ref(), "the player count", |n| {
            vec![vec![
                Seg::new(thousands(i64::from(*n)), Tone::Heading),
                Seg::new(" playing right now".to_string(), Tone::Value),
            ]]
        }),
        Section::News => loaded(view.news.as_ref(), "news", |items| news_lines(items)),
        Section::Reviews => {
            if let Some(composer) = &view.composer {
                return composer_lines(composer);
            }
            let mut lines = mine_lines(view.mine.as_ref());
            lines.extend(loaded(view.reviews.as_ref(), "reviews", review_lines));
            lines
        }
        Section::Similar => loaded(view.similar.as_ref(), "similar games", similar_lines),
    }
}

/// `1234567` as `1,234,567`.
pub(crate) fn thousands(n: i64) -> String {
    let digits = n.unsigned_abs().to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

fn price_lines(prices: &Prices) -> Vec<Vec<Seg>> {
    let mut lines = vec![vec![Seg::new(
        format!(
            "{:<8}{:<16}{:<9}{:<16}{}",
            "Region", "Price", "Discount", "Full price", "Sale ends"
        ),
        Tone::Label,
    )]];
    for q in &prices.regions {
        let row = if let Some(e) = &q.error {
            warn(format!("{:<8}couldn't load: {e}", q.country))
        } else if q.is_free {
            vec![Seg::new(format!("{:<8}Free", q.country), Tone::Value)]
        } else if !q.available {
            dim(format!("{:<8}not sold here", q.country))
        } else {
            let price = q.price.clone().unwrap_or_default();
            let (discount, full) = if q.discount_pct > 0 {
                (
                    format!("-{}%", q.discount_pct),
                    q.original_price.clone().unwrap_or_default(),
                )
            } else {
                (String::new(), String::new())
            };
            let ends = q.discount_end_date.clone().unwrap_or_default();
            vec![
                Seg::new(format!("{:<8}", q.country), Tone::Value),
                Seg::new(format!("{price:<16}"), Tone::Accent),
                Seg::new(format!("{discount:<9}"), Tone::Good),
                Seg::new(format!("{full:<16}"), Tone::Dim),
                Seg::new(ends, Tone::Dim),
            ]
        };
        lines.push(row);
    }
    lines
}

/// Collapse a news body's whitespace (feeds carry raw line breaks).
fn one_paragraph(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn news_lines(items: &[NewsItem]) -> Vec<Vec<Seg>> {
    if items.is_empty() {
        return vec![dim("No news.")];
    }
    let mut lines = Vec::new();
    for item in items {
        lines.push(vec![
            Seg::new(format!("{}  ", unix_to_ymd(item.date as i64)), Tone::Dim),
            Seg::new(item.title.clone(), Tone::Emphasis),
        ]);
        let source = [item.feed.as_str(), item.author.as_str()]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" · ");
        if !source.is_empty() {
            lines.push(dim(source));
        }
        let body = one_paragraph(&item.contents);
        if !body.is_empty() {
            lines.push(vec![Seg::new(body, Tone::Value)]);
        }
        lines.push(dim(item.url.clone()));
        lines.push(Vec::new());
    }
    lines
}

fn verdict(up: bool) -> Seg {
    if up {
        Seg::new("▲ Recommended".to_string(), Tone::Good)
    } else {
        Seg::new("▼ Not recommended".to_string(), Tone::Warning)
    }
}

/// Your review, above everyone's.
fn mine_lines(mine: Option<&Load<Option<OwnReview>>>) -> Vec<Vec<Seg>> {
    let mut lines = vec![vec![Seg::new("Your review".to_string(), Tone::Heading)]];
    match mine {
        None | Some(Load::Loading(_)) => lines.push(dim("Loading…")),
        Some(Load::Failed(e)) => lines.push(warn(format!("Couldn't load it: {e}"))),
        Some(Load::Ready(None)) => lines.push(dim(format!(
            "You haven't reviewed it; {} writes one.",
            key_of(St::WriteReview)
        ))),
        Some(Load::Ready(Some(r))) => {
            let mut notes = vec![if r.is_public {
                "public"
            } else {
                "friends only"
            }];
            if r.received_compensation {
                notes.push("received for free");
            }
            if r.comments_disabled {
                notes.push("comments off");
            }
            lines.push(vec![
                verdict(r.voted_up),
                Seg::new(
                    format!(
                        "  {}  {}  {} helpful, {} funny, {} comments",
                        unix_to_ymd(r.created as i64),
                        notes.join(", "),
                        r.votes_up,
                        r.votes_funny,
                        r.comments
                    ),
                    Tone::Dim,
                ),
            ]);
            lines.extend(
                r.text
                    .lines()
                    .map(|l| vec![Seg::new(l.to_string(), Tone::Value)]),
            );
        }
    }
    lines.push(Vec::new());
    lines
}

/// The composer: the settings line, then the text with a cursor.
fn composer_lines(composer: &ReviewComposer) -> Vec<Vec<Seg>> {
    let d = &composer.draft;
    let title = if composer.replaces {
        "Changing your review"
    } else {
        "Writing a review"
    };
    let mut settings = vec![
        verdict(d.voted_up),
        Seg::new(
            format!(
                "  {} · {} · {}",
                if d.is_public {
                    "public"
                } else {
                    "friends only"
                },
                if d.received_compensation {
                    "received for free"
                } else {
                    "paid for"
                },
                if d.comments_disabled {
                    "comments off"
                } else {
                    "comments on"
                }
            ),
            Tone::Value,
        ),
    ];
    let chars = d.text.chars().count();
    settings.push(Seg::new(
        format!("  {chars}/{}", ReviewDraft::MAX_CHARS),
        if chars > ReviewDraft::MAX_CHARS {
            Tone::Warning
        } else {
            Tone::Dim
        },
    ));
    let mut lines = vec![
        vec![
            Seg::new(title.to_string(), Tone::Heading),
            Seg::new("  (Enter starts a new line)".to_string(), Tone::Dim),
        ],
        settings,
        Vec::new(),
    ];
    let mut text: Vec<Vec<Seg>> = d
        .text
        .split('\n')
        .map(|l| vec![Seg::new(l.to_string(), Tone::Accent)])
        .collect();
    if let Some(last) = text.last_mut() {
        last.push(Seg::new("_", Tone::Key));
    }
    lines.extend(text);
    lines
}

fn review_lines(page: &ReviewPage) -> Vec<Vec<Seg>> {
    let s = &page.summary;
    let mut lines = Vec::new();
    if s.total_reviews > 0 {
        let pct = s.total_positive * 100 / s.total_reviews.max(1);
        lines.push(vec![
            Seg::new(s.label.clone(), Tone::Heading),
            Seg::new(
                format!("  {pct}% of {} positive", thousands(s.total_reviews)),
                Tone::Value,
            ),
        ]);
    } else {
        lines.push(dim("No reviews yet."));
    }
    lines.push(Vec::new());
    for r in &page.reviews {
        lines.push(vec![
            verdict(r.voted_up),
            Seg::new(
                format!(
                    "  {}  {:.1} h  {} helpful  {}",
                    r.author,
                    r.playtime_at_review_hours,
                    r.votes_up,
                    unix_to_ymd(r.created as i64)
                ),
                Tone::Dim,
            ),
        ]);
        lines.push(vec![Seg::new(one_paragraph(&r.text), Tone::Value)]);
        lines.push(Vec::new());
    }
    lines
}

fn similar_lines(listing: &Listing) -> Vec<Vec<Seg>> {
    if listing.records.is_empty() {
        return vec![dim("Nothing similar listed.")];
    }
    listing
        .records
        .iter()
        .map(|r| {
            let price = if r.is_free {
                "Free".to_string()
            } else {
                r.price.clone().unwrap_or_else(|| "—".to_string())
            };
            let mut spans = vec![
                Seg::new(format!("{:<10}", r.app_id), Tone::Dim),
                Seg::new(r.name.clone(), Tone::Value),
                Seg::new(format!("  {price}"), Tone::Accent),
            ];
            if r.discount_pct > 0 {
                spans.push(Seg::new(format!(" -{}%", r.discount_pct), Tone::Good));
            }
            if let Some(summary) = &r.review_summary {
                spans.push(Seg::new(format!("  {summary}"), Tone::Dim));
            }
            spans
        })
        .collect()
}
