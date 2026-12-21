//! What the Game info overlay says: the title, the tab bar, the shown tab's lines (the
//! store record, the DRM tickets and files on disk, or the artwork and its folder), the
//! scroll and the footer (the folder prompt, or the keys).

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use super::{GameInfoView, InfoTab};
use crate::app::browser::job::Load;
use crate::app::steam::{CheckLine, GameInfo};
use crate::keymap::{GameInfoAction as G, OverlayAction as O, hints, key_of, pair};

#[cfg(test)]
mod tests;

/// The overlay as plain values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameInfoVm {
    /// `Game info · <name>`.
    pub title: String,
    /// The tab bar, the shown tab selected.
    pub tabs: Vec<Seg>,
    /// The shown tab's lines; `label  value` fields wrap under their value.
    pub body: Vec<Vec<Seg>>,
    /// The body's first row.
    pub scroll: u16,
    /// A blank line, then the prompt or the keys.
    pub footer: Vec<Vec<Seg>>,
}

/// The width of a field's label column (`label  value` lines).
pub const LABEL_WIDTH: usize = 18;

/// The overlay.
pub fn build(view: &GameInfoView) -> GameInfoVm {
    let body = match view.tab {
        InfoTab::Details => loaded(&view.details, "the store record", details_lines),
        InfoTab::Checks => checks_lines(view),
        InfoTab::Artwork => artwork_lines(view),
    };
    GameInfoVm {
        title: format!("Game info · {}", view.name),
        tabs: tab_bar(view.tab),
        body,
        scroll: view.scroll,
        footer: footer_lines(view),
    }
}

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn warn(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Warning)]
}

fn heading(text: &str) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Heading)]
}

/// `label  value`, skipped by the callers when the value is empty.
fn field(label: &str, value: impl Into<String>) -> Vec<Seg> {
    vec![
        Seg::new(format!("{label:<LABEL_WIDTH$}"), Tone::Label),
        Seg::new(value, Tone::Value),
    ]
}

fn push_list(lines: &mut Vec<Vec<Seg>>, label: &str, items: &[String]) {
    if !items.is_empty() {
        lines.push(field(label, items.join(", ")));
    }
}

/// Collapse whitespace (store text carries raw line breaks).
fn one_paragraph(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn tab_bar(current: InfoTab) -> Vec<Seg> {
    let mut segs = Vec::new();
    for tab in InfoTab::ALL {
        let label = format!(" {} ", tab.label());
        segs.push(if tab == current {
            Seg::new(label, Tone::Selection)
        } else {
            Seg::new(label, Tone::Dim)
        });
        segs.push(Seg::new(" ", Tone::Plain));
    }
    segs
}

fn footer_lines(view: &GameInfoView) -> Vec<Vec<Seg>> {
    if let Some(text) = &view.dir_input {
        return vec![
            vec![
                Seg::new("Save to: ".to_string(), Tone::Label),
                Seg::new(text.clone(), Tone::Accent),
                Seg::new("_".to_string(), Tone::Key),
            ],
            dim("Enter keep · Esc cancel"),
        ];
    }
    let mut parts = vec![
        (key_of(O::NextTab), "tab"),
        (pair(O::Down, O::Up), "scroll"),
    ];
    match view.tab {
        InfoTab::Checks => parts.push((key_of(G::CheckAgain), "check again")),
        InfoTab::Artwork => {
            parts.push((key_of(G::SaveArtwork), "save"));
            parts.push((key_of(G::ArtworkFolder), "folder"));
        }
        InfoTab::Details => {}
    }
    parts.push(("Esc".to_string(), "close"));
    vec![Vec::new(), dim(hints(&parts))]
}

fn loaded<T>(load: &Load<T>, what: &str, build: impl Fn(&T) -> Vec<Vec<Seg>>) -> Vec<Vec<Seg>> {
    match load {
        Load::Loading(_) => vec![dim(format!("Loading {what}…"))],
        Load::Failed(e) => vec![warn(format!("Couldn't load {what}: {e}"))],
        Load::Ready(value) => build(value),
    }
}

fn details_lines(info: &GameInfo) -> Vec<Vec<Seg>> {
    let d = &info.details;
    let mut lines = Vec::new();
    lines.push(vec![
        Seg::new(d.name.clone(), Tone::Emphasis),
        Seg::new(format!("  {} · app {}", d.app_type, d.app_id), Tone::Dim),
    ]);
    if !d.short_description.is_empty() {
        lines.push(vec![Seg::new(
            one_paragraph(&d.short_description),
            Tone::Value,
        )]);
    }
    lines.push(Vec::new());

    push_list(&mut lines, "Developers", &d.developers);
    push_list(&mut lines, "Publishers", &d.publishers);
    push_list(&mut lines, "Franchises", &d.franchises);
    let mut release = d.release_date.clone().unwrap_or_default();
    if d.coming_soon {
        release.push_str(" (coming soon)");
    }
    if d.is_early_access {
        release.push_str(" (early access)");
    }
    if !release.trim().is_empty() {
        lines.push(field("Release", release.trim().to_string()));
    }
    let price = if d.is_free {
        "Free".to_string()
    } else {
        match (&d.price, d.discount_pct, &d.original_price) {
            (Some(p), pct, Some(orig)) if pct > 0 => format!("{p} (-{pct}%, was {orig})"),
            (Some(p), _, _) => p.clone(),
            (None, _, _) => String::new(),
        }
    };
    if !price.is_empty() {
        lines.push(field("Price", format!("{price} [{}]", d.country)));
    }
    if d.region_locked {
        lines.push(field("Region", "not sold in your region"));
    }
    push_list(&mut lines, "Platforms", &d.platforms);
    if let Some(reviews) = &d.review_summary {
        lines.push(field("Reviews", reviews.clone()));
    }
    if let Some(r) = &d.rating {
        let mut text = format!("{} {}", r.system.to_uppercase(), r.rating);
        if r.required_age > 0 {
            text.push_str(&format!(", {}+", r.required_age));
        }
        if !r.descriptors.is_empty() {
            text.push_str(&format!(" ({})", r.descriptors.join(", ")));
        }
        lines.push(field("Rating", text));
    }
    let tags: Vec<String> = d.tags.iter().filter_map(|t| t.name.clone()).collect();
    push_list(&mut lines, "Tags", &tags);
    if info.dlc_count > 0 {
        lines.push(field("DLC", info.dlc_count.to_string()));
    }
    lines.push(field(
        "Media",
        format!(
            "{} screenshots, {} trailers",
            d.screenshots.len(),
            d.trailers.len()
        ),
    ));

    if let Some(web) = &info.extended {
        push_list(&mut lines, "Genres", &web.genres);
        push_list(&mut lines, "Categories", &web.categories);
        if let Some(score) = web.metacritic {
            let url = web.metacritic_url.clone().unwrap_or_default();
            lines.push(field(
                "Metacritic",
                format!("{score}  {url}").trim().to_string(),
            ));
        }
        if let Some(site) = &web.website {
            lines.push(field("Website", site.clone()));
        }
    }

    if !d.links.is_empty() {
        lines.push(Vec::new());
        lines.push(heading("Links"));
        for link in &d.links {
            lines.push(field(&format!("  {}", link.kind), link.url.clone()));
        }
    }
    if !d.purchase_options.is_empty() {
        lines.push(Vec::new());
        lines.push(heading("Sold as"));
        for o in &d.purchase_options {
            let mut text = o.name.clone();
            if let Some(p) = &o.price {
                text.push_str(&format!("  {p}"));
            }
            if o.discount_pct > 0 {
                text.push_str(&format!(" (-{}%)", o.discount_pct));
            }
            lines.push(vec![Seg::new(format!("  {text}"), Tone::Value)]);
        }
    }
    if let Some(web) = &info.extended {
        for (title, reqs) in [
            ("Minimum requirements", &web.requirements_minimum),
            ("Recommended requirements", &web.requirements_recommended),
        ] {
            if !reqs.is_empty() {
                lines.push(Vec::new());
                lines.push(heading(title));
                for r in reqs {
                    lines.push(vec![Seg::new(format!("  {r}"), Tone::Value)]);
                }
            }
        }
    }
    if !d.full_description.is_empty() {
        lines.push(Vec::new());
        lines.push(heading("About"));
        lines.push(vec![Seg::new(
            one_paragraph(&d.full_description),
            Tone::Value,
        )]);
    }
    lines
}

fn check(label: &str, line: &CheckLine) -> Vec<Seg> {
    let (mark, style) = if line.ok {
        ("✓", Tone::Good)
    } else {
        ("✗", Tone::Warning)
    };
    vec![
        Seg::new(format!("{mark} "), style),
        Seg::new(format!("{label:<22}"), Tone::Label),
        Seg::new(line.text.clone(), Tone::Value),
    ]
}

fn checks_lines(view: &GameInfoView) -> Vec<Vec<Seg>> {
    let mut lines = vec![heading("DRM tickets")];
    match &view.drm {
        None | Some(Load::Loading(_)) => lines.push(dim("Asking Steam…")),
        Some(Load::Failed(e)) => lines.push(warn(format!("Couldn't check: {e}"))),
        Some(Load::Ready(drm)) => {
            lines.push(check("Ownership ticket", &drm.ownership));
            lines.push(check("Encrypted app ticket", &drm.encrypted));
        }
    }
    #[cfg(feature = "install")]
    {
        lines.push(Vec::new());
        lines.push(heading("Files"));
        match &view.files {
            None | Some(Load::Loading(_)) => lines.push(dim("Looking…")),
            Some(Load::Failed(e)) => lines.push(warn(format!("Couldn't check: {e}"))),
            Some(Load::Ready(files)) => {
                let text = if files.available {
                    "installed, files present".to_string()
                } else {
                    "not installed, or files missing".to_string()
                };
                lines.push(check(
                    "Available",
                    &CheckLine {
                        ok: files.available,
                        text,
                    },
                ));
                if let Some(path) = &files.install_path {
                    lines.push(field("  Path", path.clone()));
                }
                if files.pinned {
                    lines.push(field(
                        "  Pinned",
                        format!("{} depot(s) held at their version", files.pinned_depots),
                    ));
                }
                lines.push(match &files.shader_cache {
                    Some((path, bytes)) => field(
                        "  Shader cache",
                        format!("{} in {path}", gaki_core::core::utils::human_bytes(*bytes)),
                    ),
                    None => field("  Shader cache", "none".to_string()),
                });
            }
        }
    }
    lines
}

fn artwork_lines(view: &GameInfoView) -> Vec<Vec<Seg>> {
    let mut lines = vec![field("Save to", view.save_dir.clone()), Vec::new()];
    lines.extend(loaded(&view.details, "the artwork list", |info| {
        let a = &info.details.assets;
        let mut rows = Vec::new();
        for (kind, url) in [
            ("header", &a.header),
            ("capsule", &a.capsule),
            ("hero", &a.hero),
            ("background", &a.background),
            ("logo", &a.logo),
        ] {
            rows.push(match url {
                Some(url) => field(kind, url.clone()),
                None => vec![
                    Seg::new(format!("{kind:<18}"), Tone::Label),
                    Seg::new("none".to_string(), Tone::Dim),
                ],
            });
        }
        rows
    }));
    match &view.saving {
        None => {}
        Some(Load::Loading(_)) => {
            lines.push(Vec::new());
            lines.push(dim("Saving…"));
        }
        Some(Load::Failed(e)) => {
            lines.push(Vec::new());
            lines.push(warn(format!("Couldn't save: {e}")));
        }
        Some(Load::Ready(saved)) => {
            lines.push(Vec::new());
            lines.push(heading("Saved"));
            if saved.is_empty() {
                lines.push(dim("The store lists no artwork for this game."));
            }
            for image in saved {
                lines.push(check(
                    image.kind,
                    &CheckLine {
                        ok: image.result.is_ok(),
                        text: match &image.result {
                            Ok(path) => path.clone(),
                            Err(e) => e.clone(),
                        },
                    },
                ));
            }
        }
    }
    lines
}
