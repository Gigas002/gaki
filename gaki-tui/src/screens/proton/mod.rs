//! The Proton runtimes overlay: the runtimes on disk and the official ones to
//! install, the default and the installed ones marked; up and down pick one, keys make
//! it the default, install it, or uninstall it (after a yes/no prompt).
//!
//! ```text
//! ╭Proton runtimes ([d] default  [i] install)────╮
//! │  Proton 9.0  [default]                       │
//! │▶ Proton Experimental                         │
//! │  GE-Proton9-1  [installed]                   │
//! │                                              │
//! ╰──────────────────────────────────────────────╯
//! ```

pub mod view;
pub mod view_model;

use ratatui::crossterm::event::KeyCode;

use crate::app::browser::Browser;
use crate::app::client::Client;
use crate::app::steam;
use crate::keymap::{Key, OverlayAction as O};
use crate::screens::{common, own};
use crate::utils::error::TuiError;

impl Browser {
    /// Fetch the Proton/Wine runtimes and open the overlay (blocking); the
    /// selection resets to the first row.
    pub fn open_proton(&mut self) -> Result<(), TuiError> {
        self.protons = steam::proton_list()?;
        self.proton_index = 0;
        self.show_proton = true;
        Ok(())
    }

    /// Close the Proton overlay and drop its contents.
    pub fn close_proton(&mut self) {
        self.show_proton = false;
        self.confirm_proton_uninstall = false;
        self.protons.clear();
        self.proton_index = 0;
    }

    /// Re-fetch the Proton runtimes (e.g. after an install/uninstall) while
    /// keeping the current row highlighted. A fetch error leaves the list as-is.
    pub fn refresh_proton(&mut self) {
        if let Ok(protons) = steam::proton_list() {
            self.protons = protons;
            self.proton_index = self.proton_index.min(self.protons.len().saturating_sub(1));
        }
    }

    /// The current Proton install/uninstall status line, if any work is in
    /// flight or just finished (cloned out of the shared status cell).
    pub fn proton_status_line(&self) -> Option<String> {
        self.proton_status
            .lock()
            .ok()
            .and_then(|s| s.as_ref().map(|st| st.state.clone()))
    }

    /// Drop any leftover Proton status line.
    pub fn clear_proton_status(&self) {
        if let Ok(mut guard) = self.proton_status.lock() {
            *guard = None;
        }
    }

    /// Whether the highlighted runtime can be uninstalled (an installed official
    /// build). Drives whether the uninstall key/confirm is offered.
    pub fn selected_proton_uninstallable(&self) -> bool {
        self.selected_proton()
            .map(|p| p.uninstallable())
            .unwrap_or(false)
    }

    /// Uninstall the highlighted official runtime and refresh the list. A
    /// no-op unless the highlighted runtime is uninstallable.
    #[cfg(feature = "install")]
    pub fn do_proton_uninstall(&mut self) -> Result<(), TuiError> {
        let name = match self.selected_proton() {
            Some(p) if p.uninstallable() => p.name.clone(),
            _ => return Ok(()),
        };
        steam::proton_uninstall(&name)?;
        self.refresh_proton();
        Ok(())
    }

    /// The highlighted Proton runtime, if any.
    pub fn selected_proton(&self) -> Option<&steam::ProtonRuntime> {
        self.protons.get(self.proton_index)
    }

    /// Highlight the next runtime, wrapping around.
    pub fn proton_next(&mut self) {
        if self.protons.is_empty() {
            self.proton_index = 0;
            return;
        }
        self.proton_index = (self.proton_index + 1) % self.protons.len();
    }

    /// Highlight the previous runtime, wrapping around.
    pub fn proton_previous(&mut self) {
        if self.protons.is_empty() {
            self.proton_index = 0;
            return;
        }
        self.proton_index = if self.proton_index == 0 {
            self.protons.len() - 1
        } else {
            self.proton_index - 1
        };
    }
}

/// Keys in the Proton overlay: make the highlighted runtime the default, install it,
/// ask to uninstall it, move, close.
#[cfg_attr(not(feature = "install"), allow(unused_variables))]
pub(crate) fn key(browser: &mut Browser, client: &Client, key: Key) {
    let input = key.code;
    // Proton overlay: navigate, set the highlighted runtime as
    // the global default, install it, or uninstall a custom one.
    use crate::keymap::ProtonAction as Pr;
    match own::<Pr>(key, None) {
        _ if input == KeyCode::Esc => browser.close_proton(),
        None => match common(key) {
            Some(O::Close) => browser.close_proton(),
            Some(O::Down) => browser.proton_next(),
            Some(O::Up) => browser.proton_previous(),
            _ => {}
        },
        Some(Pr::MakeDefault) => {
            if let Some(p) = browser.selected_proton() {
                let _ = steam::proton_default(&p.name);
                // Re-fetch so the [default] marker updates,
                // keeping the current row highlighted.
                let keep = browser.proton_index;
                if browser.open_proton().is_ok() {
                    browser.proton_index = keep.min(browser.protons.len().saturating_sub(1));
                }
            }
        }
        #[cfg(feature = "install")]
        Some(Pr::Install) => {
            // Queue a (long-running) download off the UI thread;
            // progress streams into the proton status cell.
            if let Some(p) = browser.selected_proton()
                && !p.installed
            {
                browser.clear_proton_status();
                let _ = client.proton_install(&p.name, browser.proton_status.clone());
            }
        }
        #[cfg(feature = "install")]
        Some(Pr::Uninstall) => {
            // Only installed official runtimes are removable.
            if browser.selected_proton_uninstallable() {
                browser.confirm_proton_uninstall = true;
            }
        }
        #[cfg(not(feature = "install"))]
        Some(Pr::Install | Pr::Uninstall) => {}
    }
}

/// Keys in the uninstall prompt over the Proton overlay: `y` uninstalls the runtime and
/// refreshes the list, any other key cancels.
#[cfg(feature = "install")]
pub(crate) fn confirm_key(browser: &mut Browser, key: Key) {
    let input = key.code;
    // Proton uninstall confirmation: y confirms (remove the
    // custom runtime + refresh), anything else cancels.
    match input {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            let _ = browser.do_proton_uninstall();
            browser.confirm_proton_uninstall = false;
        }
        _ => browser.confirm_proton_uninstall = false,
    }
}
