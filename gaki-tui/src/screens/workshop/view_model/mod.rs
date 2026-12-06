//! What the Workshop overlay says, in one of three panes: the status list (installed
//! and subscribed items with update badges, the keys or the uninstall question), the
//! browse pane (the query, a status line, the results) or a result's comments (a
//! status line, the draft or the keys, then each comment).

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::keymap::{
    OverlayAction as O, WorkshopAction as W, WorkshopBrowseAction as B,
    WorkshopCommentsAction as Wc, hints, key_of, pair,
};
use crate::utils::bytes::convert;

#[cfg(test)]
mod tests;

/// The overlay's shown pane, `rows` tall inside its border (the status list keeps the
/// highlight within them).
pub fn build(browser: &Browser, rows: usize) -> Props {
    if browser.workshop_browse {
        if browser.workshop_comments_open {
            comments(browser)
        } else {
            browse(browser)
        }
    } else {
        status_list(browser, rows)
    }
}

/// The comments sub-pane: the item id in the title, a status/spinner line, then
/// each comment as an author header followed by its body. Scrolled by
/// `browser.workshop_comments_scroll`.
fn comments(browser: &Browser) -> Props {
    let title = format!(
        "Comments — item {} (Esc: back)",
        browser.workshop_comments_id()
    );
    let mut lines: Vec<Vec<Seg>> = Vec::new();

    if browser.workshop_comments_loading {
        lines.push(vec![Seg::new("Loading comments…", Tone::Accent)]);
    } else if !browser.workshop_comments_status.is_empty() {
        lines.push(vec![Seg::new(
            browser.workshop_comments_status.clone(),
            Tone::Dim,
        )]);
    } else {
        lines.push(vec![Seg::new(
            format!("{} comment(s)", browser.workshop_comments.len()),
            Tone::Dim,
        )]);
    }
    match &browser.workshop_tasks.comment {
        Some(draft) if draft.confirming => {
            lines.push(vec![Seg::new(
                format!("Post “{}”? It is public.", draft.text.trim()),
                Tone::Warning,
            )]);
            lines.push(vec![Seg::new("[y] post  [n] keep editing", Tone::Dim)]);
        }
        Some(draft) => {
            lines.push(vec![
                Seg::new("Comment: ", Tone::Label),
                Seg::new(draft.text.clone(), Tone::Accent),
                Seg::new("_", Tone::Key),
            ]);
            lines.push(vec![Seg::new("Enter post · Esc cancel", Tone::Dim)]);
        }
        None => lines.push(vec![Seg::new(
            hints(&[
                (key_of(Wc::Write), "write a comment"),
                (pair(O::Down, O::Up), "scroll"),
                ("Esc".to_string(), "back"),
            ]),
            Tone::Dim,
        )]),
    }
    lines.push(Vec::new());

    for comment in browser
        .workshop_comments
        .iter()
        .skip(browser.workshop_comments_scroll)
    {
        lines.push(vec![Seg::new(comment.display_author(), Tone::Accent)]);
        lines.push(vec![Seg::new(comment.message.clone(), Tone::Value)]);
        lines.push(Vec::new());
    }

    Props { title, lines }
}

/// The status list: a status line, the rows (● installed, ○ subscribed
/// only, with an update badge), and the key hints or the uninstall confirm.
/// The highlight is kept within the `rows` the overlay has.
fn status_list(browser: &Browser, rows: usize) -> Props {
    let items = &browser.workshop;
    let tasks = &browser.workshop_tasks;
    let title = format!("Workshop ({})", items.len());
    let mut lines: Vec<Vec<Seg>> = Vec::new();

    let status = tasks.status_line();
    lines.push(if tasks.is_loading() {
        vec![Seg::new("Loading…", Tone::Accent)]
    } else if let Some(e) = &tasks.list_error {
        vec![Seg::new(format!("Couldn't load: {e}"), Tone::Warning)]
    } else if !status.is_empty() {
        vec![Seg::new(status, Tone::Accent)]
    } else {
        let outdated = items.iter().filter(|i| i.update_available).count();
        vec![Seg::new(
            format!("{outdated} update(s) available"),
            Tone::Dim,
        )]
    });
    lines.push(Vec::new());

    let footer = match &tasks.confirm {
        Some(confirm) => vec![
            vec![Seg::new(
                format!("Uninstall {}? Its files are deleted.", confirm.title),
                Tone::Warning,
            )],
            vec![Seg::new("[y] yes  [n] no", Tone::Dim)],
        ],
        None => vec![vec![Seg::new(
            hints(&[
                (key_of(W::Install), "install/update"),
                (key_of(W::Uninstall), "uninstall"),
                (key_of(W::UpdateAll), "update all"),
                (key_of(W::Reload), "reload"),
                (key_of(W::Browse), "browse"),
                ("Esc".to_string(), "close"),
            ]),
            Tone::Dim,
        )]],
    };

    if items.is_empty() && !tasks.is_loading() {
        lines.push(vec![Seg::new(
            "Nothing installed or subscribed.",
            Tone::Base,
        )]);
        lines.push(vec![Seg::new(
            "Press 'b' to browse and subscribe.",
            Tone::Dim,
        )]);
    }

    // Rows left for the list once the status line and footer are in.
    let room = rows.saturating_sub(lines.len() + footer.len() + 1).max(1);
    let skip = browser.workshop_selected.saturating_sub(room - 1);
    for (i, item) in items.iter().enumerate().skip(skip).take(room) {
        let selected = i == browser.workshop_selected;
        let (glyph, glyph_style) = if item.installed {
            ("● ", Tone::Good)
        } else {
            ("○ ", Tone::Dim)
        };
        let title_style = if selected {
            Tone::Selection
        } else {
            Tone::Value
        };
        let mut spans = vec![
            Seg::new(if selected { "> " } else { "  " }, Tone::Accent),
            Seg::new(glyph, glyph_style),
            Seg::new(item.display_title(), title_style),
        ];
        if let Some(id) = item.id {
            spans.push(Seg::new(format!("  {id}"), Tone::Dim));
        }
        if item.update_available {
            spans.push(Seg::new("  update available", Tone::Warning));
        }
        if !item.subscribed {
            spans.push(Seg::new("  not subscribed", Tone::Dim));
        }
        lines.push(spans);
    }
    lines.push(Vec::new());
    lines.extend(footer);

    Props { title, lines }
}

/// The browse/search pane: a query input line, a status/hint line, then the
/// result rows with the highlight marked and each row tagged subscribed/not.
fn browse(browser: &Browser) -> Props {
    let mut parts = vec!["Enter: search".to_string()];
    for (key, what) in [
        (key_of(B::Subscribe), "sub"),
        (pair(B::RateUp, B::RateDown), "rate"),
        (key_of(B::Comments), "comments"),
        (key_of(B::Install), "install"),
    ] {
        if !key.is_empty() {
            parts.push(format!("{key}: {what}"));
        }
    }
    parts.push("Esc: back".to_string());
    let title = format!("Workshop browse — {}", parts.join(", "));
    let mut lines: Vec<Vec<Seg>> = Vec::new();

    // Query input line.
    lines.push(vec![
        Seg::new("Search: ", Tone::Dim),
        Seg::new(browser.workshop_query.clone(), Tone::Value),
        Seg::new("_", Tone::Accent),
    ]);

    // Status / progress / hint line.
    let job = browser.workshop_tasks.status_line();
    let status = if browser.workshop_searching {
        Seg::new("Searching…", Tone::Accent)
    } else if browser.workshop_tasks.job.is_some() {
        Seg::new(job, Tone::Accent)
    } else if !browser.workshop_status.is_empty() {
        Seg::new(browser.workshop_status.clone(), Tone::Dim)
    } else {
        Seg::new(
            format!("{} result(s)", browser.workshop_results.len()),
            Tone::Dim,
        )
    };
    lines.push(vec![status]);
    lines.push(Vec::new());

    if browser.workshop_results.is_empty() {
        lines.push(vec![Seg::new(
            "Type a query and press Enter to search the Workshop.",
            Tone::Dim,
        )]);
    } else {
        for (i, item) in browser.workshop_results.iter().enumerate() {
            let selected = i == browser.workshop_index;
            let marker = if selected { "> " } else { "  " };
            let (tag, tag_style) = if item.subscribed {
                ("[subscribed] ", Tone::Good)
            } else {
                ("[          ] ", Tone::Dim)
            };
            let title_style = if selected { Tone::Accent } else { Tone::Value };
            let mut spans = vec![
                Seg::new(marker, Tone::Accent),
                Seg::new(tag, tag_style),
                Seg::new(item.display_title(), title_style),
            ];
            if item.file_size > 0 {
                spans.push(Seg::new(
                    format!(" ({})", convert(item.file_size as f64)),
                    Tone::Dim,
                ));
            }
            lines.push(spans);
        }
    }

    Props { title, lines }
}
