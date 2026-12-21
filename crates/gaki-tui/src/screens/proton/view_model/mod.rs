//! What the Proton overlay says: the status of a running install and the keys this
//! build and this row allow in the title, and a row per runtime.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::molecules::pick_list::{Props, Row};
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;
use crate::app::steam::ProtonRuntime;
use crate::keymap::{ProtonAction, hints, key_of};

#[cfg(test)]
mod tests;

/// The overlay's title and rows.
pub fn build(browser: &Browser) -> Props {
    let mut title = match browser.proton_status_line() {
        Some(status) => format!("Proton runtimes — {status} ("),
        None => "Proton runtimes (".to_string(),
    };
    let install = cfg!(feature = "install");
    let parts: Vec<(String, &str)> = [
        Some((key_of(ProtonAction::MakeDefault), "default")),
        install.then(|| (key_of(ProtonAction::Install), "install")),
        (install && browser.selected_proton_uninstallable())
            .then(|| (key_of(ProtonAction::Uninstall), "uninstall")),
    ]
    .into_iter()
    .flatten()
    .collect();
    title.push_str(&hints(&parts));
    title.push(')');
    Props {
        title,
        rows: browser
            .protons
            .iter()
            .enumerate()
            .map(|(i, entry)| row(entry, i == browser.proton_index))
            .collect(),
        empty: "No runtimes.".into(),
    }
}

/// One runtime: dimmed unless installed; `[default]` or `[installed]` after it.
fn row(entry: &ProtonRuntime, selected: bool) -> Row {
    let tone = if entry.installed {
        Tone::Value
    } else {
        Tone::Dim
    };
    let mut rest = Vec::new();
    if entry.is_default {
        rest.push(Seg::new("  ", Tone::Plain));
        rest.push(Seg::new("[default]", Tone::Heading));
    } else if entry.installed {
        rest.push(Seg::new("  ", Tone::Plain));
        rest.push(Seg::new("[installed]", Tone::Good));
    }
    Row {
        selected,
        label: Seg::new(entry.name.clone(), tone),
        rest,
    }
}
