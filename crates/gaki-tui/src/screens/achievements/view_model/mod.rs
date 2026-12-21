//! What the achievements overlay says: the count in the title, and a row per
//! achievement from the scroll position on.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::Achievement;

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    let items = &browser.achievements;
    let unlocked = items.iter().filter(|a| a.unlocked).count();
    let title = format!("Achievements ({} unlocked / {})", unlocked, items.len());
    if items.is_empty() {
        return Props {
            title,
            lines: vec![vec![Seg::new("No achievements.", Tone::Plain)]],
        };
    }
    let lines = items.iter().skip(browser.ach_scroll).map(row).collect();
    Props { title, lines }
}

/// One achievement: unlocked or not, its name (a hidden one's marked unless it's
/// unlocked) and how rare it is.
fn row(a: &Achievement) -> Vec<Seg> {
    let (glyph, glyph_tone) = if a.unlocked {
        ("✓ ", Tone::Good)
    } else {
        ("○ ", Tone::Dim)
    };
    let name = if a.visible || a.unlocked {
        a.name.clone()
    } else if a.name.is_empty() {
        "(hidden)".to_string()
    } else {
        format!("{} (hidden)", a.name)
    };
    let name_tone = if a.unlocked { Tone::Value } else { Tone::Dim };
    vec![
        Seg::new(glyph, glyph_tone),
        Seg::new(name, name_tone),
        Seg::new(format!(" ({:.1}%)", a.rarity), Tone::Dim),
    ]
}
