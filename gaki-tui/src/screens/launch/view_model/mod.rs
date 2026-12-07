//! What the launch options overlay says: the count in the title and a row per option
//! from the scroll position on.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::text_panel::Props;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::LaunchOption;

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    let items = &browser.launch_options;
    let title = format!("Launch options ({})", items.len());
    if items.is_empty() {
        return Props {
            title,
            lines: vec![vec![Seg::new("No launch options.", Tone::Dim)]],
        };
    }
    let lines = items.iter().skip(browser.launch_scroll).map(row).collect();
    Props { title, lines }
}

/// One option: its name, the command (only the arguments when the name is the
/// executable) and the systems it's for.
fn row(o: &LaunchOption) -> Vec<Seg> {
    let name = o.display_name();
    let command = if name == o.executable {
        o.arguments.trim().to_string()
    } else {
        o.command()
    };
    let mut segs = vec![Seg::new(name, Tone::Value)];
    if !command.is_empty() {
        segs.push(Seg::new(format!("  {}", command), Tone::Dim));
    }
    segs.push(Seg::new(format!("  [{}]", o.os_tag()), Tone::Accent));
    segs
}
