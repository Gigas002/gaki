//! What the game settings overlay says: each row's value or what it falls back to, the
//! wrappers, then the text prompt, the status or the keys.

use gaki_tui_ui::atoms::marker::selection_marker;
use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use super::{GameConfigRow, join_words};
use crate::app::browser::Browser;
use crate::app::steam::GameSettings;
use crate::keymap::{GameSettingsAction as Gs, hints, key_of};

#[cfg(test)]
mod tests;

const TITLE: &str = "Game settings";

/// The value each row shows, in [`GameConfigRow::ALL`]'s order: the game's own
/// setting, or in parentheses what applies without one.
pub fn values(cfg: Option<&GameSettings>) -> [String; 6] {
    let profile = match cfg {
        Some(GameSettings {
            profile: Some(p), ..
        }) => p.clone(),
        Some(GameSettings {
            effective_profile: Some(p),
            ..
        }) => format!("(default: {p})"),
        _ => "(none)".to_string(),
    };
    let platform = cfg
        .and_then(|c| c.platform.clone())
        .unwrap_or_else(|| "(auto)".to_string());
    let steam = match cfg {
        Some(c) => c
            .steam
            .clone()
            .unwrap_or_else(|| format!("(profile: {})", c.effective_steam)),
        None => "(auto)".to_string(),
    };
    let args = match cfg {
        Some(c) if !c.args.is_empty() => join_words(&c.args),
        _ => "(none)".to_string(),
    };
    let env = match cfg {
        Some(c) if !c.env.is_empty() => {
            let own: Vec<String> = c.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
            join_words(&own)
        }
        Some(c) if !c.effective_env.is_empty() => format!(
            "(profile: {})",
            c.effective_env
                .keys()
                .cloned()
                .collect::<Vec<_>>()
                .join(" ")
        ),
        _ => "(none)".to_string(),
    };
    let shader_cache = match cfg {
        Some(GameSettings {
            shader_cache: Some(s),
            ..
        }) => s.clone(),
        Some(GameSettings {
            effective_shader_cache: Some(dir),
            ..
        }) => format!("(profile: {})", dir.display()),
        _ => "(profile: off)".to_string(),
    };
    [profile, platform, steam, args, env, shader_cache]
}

/// The overlay's lines.
pub fn build(browser: &Browser) -> Props {
    let cfg = browser.game_config.as_ref();
    let mut lines: Vec<Vec<Seg>> = Vec::new();
    for (i, (row, value)) in GameConfigRow::ALL.into_iter().zip(values(cfg)).enumerate() {
        let selected = i == browser.game_config_index;
        let tone = if selected {
            Tone::Selection
        } else {
            Tone::Value
        };
        let label_tone = if selected { tone } else { Tone::Label };
        lines.push(vec![
            Seg::new(selection_marker(selected), tone),
            Seg::new(format!("{}: ", row.label()), label_tone),
            Seg::new(value, tone),
        ]);
    }
    let wrappers = cfg.map(|c| c.wrappers.join(" ")).unwrap_or_default();
    lines.push(vec![
        Seg::new("  ", Tone::Plain),
        Seg::new("Wrappers: ", Tone::Label),
        Seg::new(
            if wrappers.is_empty() {
                "(none)".to_string()
            } else {
                wrappers
            },
            Tone::Value,
        ),
    ]);
    lines.push(vec![Seg::new(
        "  edit with: gaki-cli config game <id> --wrapper ...",
        Tone::Dim,
    )]);
    lines.push(Vec::new());
    if let Some(input) = &browser.game_config_input {
        let prompt = match browser.game_config_row() {
            GameConfigRow::Args => "Arguments: ",
            GameConfigRow::Env => "Variables (KEY=VALUE): ",
            _ => "Shader cache (directory or off): ",
        };
        lines.push(vec![
            Seg::new(prompt, Tone::Label),
            Seg::new(input.clone(), Tone::Accent),
            Seg::new("_", Tone::Key),
        ]);
        let hint = if browser.game_config_status.is_empty() {
            "Enter to save (empty clears) · Esc to cancel · quote words with spaces".to_string()
        } else {
            browser.game_config_status.clone()
        };
        lines.push(vec![Seg::new(hint, Tone::Dim)]);
    } else {
        let status = if !browser.game_config_status.is_empty() {
            browser.game_config_status.clone()
        } else {
            hints(&[(key_of(Gs::Edit), "change"), ("Esc".to_string(), "close")])
        };
        lines.push(vec![Seg::new(status, Tone::Dim)]);
    }
    Props {
        title: TITLE.into(),
        lines,
    }
}
