//! What the profile overlay says: the name in the title, the profile's fields in
//! `gaki-cli user`'s order (or how the lookup goes), and the lookup prompt or the keys.

use gaki_app::social::{persona_state_label, visibility_label};
use gaki_core::steam_client::{UserProfile, unix_to_ymd};
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use super::ProfileView;
use crate::app::browser::job::Load;
use crate::keymap::{OverlayAction as O, UserProfileAction as Up, hints, key_of, pair};

#[cfg(test)]
mod tests;

/// The overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileVm {
    /// The panel's title.
    pub title: String,
    /// The profile's lines, wrapped to the panel.
    pub body: Vec<Vec<Seg>>,
    /// The prompt or the keys, at the bottom.
    pub footer: Vec<Vec<Seg>>,
    /// How far the body is scrolled.
    pub scroll: u16,
}

fn dim(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Dim)]
}

fn warn(text: impl Into<String>) -> Vec<Seg> {
    vec![Seg::new(text, Tone::Warning)]
}

fn field(label: &str, value: impl Into<String>) -> Vec<Seg> {
    vec![
        Seg::new(format!("{label:<11}"), Tone::Label),
        Seg::new(value, Tone::Value),
    ]
}

fn date(secs: u64) -> String {
    unix_to_ymd(secs as i64)
}

/// The overlay for `view`.
pub fn build(view: &ProfileView) -> ProfileVm {
    let title = match view.loaded().and_then(|p| p.persona_name.clone()) {
        Some(name) => format!("Profile · {name}"),
        None => "Profile".to_string(),
    };
    let body = match &view.profile {
        None => vec![dim("Type who to look up.")],
        Some(Load::Loading(_)) => vec![dim(format!("Looking up {}…", view.query))],
        Some(Load::Failed(e)) => vec![warn(format!("Couldn't look up {}: {e}", view.query))],
        Some(Load::Ready(profile)) => profile_lines(profile),
    };
    ProfileVm {
        title,
        body,
        footer: footer(view),
        scroll: view.scroll,
    }
}

/// The profile as lines, in `gaki-cli user`'s order.
pub fn profile_lines(profile: &UserProfile) -> Vec<Vec<Seg>> {
    let mut lines = vec![
        vec![
            Seg::new(
                profile
                    .persona_name
                    .clone()
                    .unwrap_or_else(|| "(no persona name)".to_string()),
                Tone::Accent,
            ),
            Seg::new(format!("  ({})", profile.steam_id), Tone::Dim),
        ],
        Vec::new(),
        field("Profile", profile.profile_url.clone()),
    ];
    if let Some(url) = &profile.avatar_url {
        lines.push(field("Avatar", url.clone()));
    }
    let limited = if profile.is_limited {
        ", limited account"
    } else {
        ""
    };
    lines.push(field(
        "Privacy",
        format!("{}{limited}", visibility_label(profile.visibility)),
    ));
    if let Some(name) = &profile.real_name {
        lines.push(field("Name", name.clone()));
    }
    if let Some(place) = &profile.location {
        lines.push(field("Location", place.clone()));
    }
    if let Some(t) = profile.created {
        lines.push(field("Created", date(t)));
    }
    lines.push(field("Status", persona_state_label(profile.persona_state)));
    match (&profile.game_name, profile.game_app_id) {
        (Some(game), _) => lines.push(field("Playing", game.clone())),
        (None, Some(id)) => lines.push(field("Playing", format!("app {id}"))),
        _ => {}
    }
    if let Some(t) = profile.last_logoff {
        lines.push(field("Last seen", date(t)));
    }
    if let Some(headline) = &profile.headline {
        lines.push(field("Headline", headline.clone()));
    }
    if let Some(summary) = &profile.summary {
        lines.push(Vec::new());
        for line in gaki_core::web::store::strip_html(summary).lines() {
            lines.push(vec![Seg::new(line, Tone::Value)]);
        }
    }
    if let Some(t) = profile.ban_expires {
        lines.push(Vec::new());
        lines.push(warn(format!("Community ban until {}", date(t))));
    }
    lines
}

fn footer(view: &ProfileView) -> Vec<Vec<Seg>> {
    if let Some(text) = &view.input {
        return vec![
            vec![
                Seg::new("Look up: ", Tone::Label),
                Seg::new(text.clone(), Tone::Accent),
                Seg::new("_", Tone::Key),
            ],
            dim("SteamID64, profile URL, friend name or `me` · Enter look up · Esc cancel"),
        ];
    }
    let mut parts = vec![
        (pair(O::Down, O::Up), "scroll"),
        (key_of(Up::Lookup), "look someone up"),
    ];
    if view.loaded().is_some_and(|p| !p.profile_url.is_empty()) {
        parts.push((key_of(Up::ProfilePage), "profile page"));
    }
    parts.push(("Esc".to_string(), "close"));
    vec![dim(hints(&parts))]
}
