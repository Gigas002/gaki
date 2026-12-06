//! What each prompt says: its title, what to type, what's typed and how the job goes.

use gaki_tui_ui::molecules::prompt::Props;

use super::Prompt;
use crate::app::browser::Browser;

#[cfg(test)]
mod tests;

/// The prompt's wording and contents.
pub fn build(browser: &Browser, prompt: Prompt) -> Props {
    let (title, label, value, status) = match prompt {
        Prompt::Move => (
            "Move install",
            "Destination library folder:",
            &browser.move_path,
            &browser.move_status,
        ),
        Prompt::Relink => (
            "Relink install",
            "Destination library folder:",
            &browser.relink_path,
            &browser.relink_status,
        ),
        Prompt::Import => (
            "Import install",
            "Library folder with the existing files:",
            &browser.import_path,
            &browser.import_status,
        ),
    };
    Props {
        title: format!("{title} ([Enter] confirm, [Esc] cancel)"),
        label: label.into(),
        value: value.clone(),
        status: status.clone(),
    }
}
