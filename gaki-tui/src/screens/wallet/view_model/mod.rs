//! What the wallet overlay says: the balance and the country, or that it's
//! unavailable.

use gaki_tui_ui::atoms::text::Seg;
use gaki_tui_ui::tokens::Tone;

use crate::app::browser::Browser;

#[cfg(test)]
mod tests;

/// The overlay: a title and centred lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WalletVm {
    /// The panel's title.
    pub title: String,
    /// The lines, each one piece (an empty piece is a blank line).
    pub lines: Vec<Seg>,
}

/// The overlay's lines.
pub fn build(browser: &Browser) -> WalletVm {
    let blank = || Seg::new("", Tone::Plain);
    let lines = match &browser.wallet_info {
        Some(info) => {
            let mut lines = vec![
                blank(),
                Seg::new(info.formatted.clone(), Tone::Heading),
                blank(),
            ];
            if !info.country.is_empty() {
                lines.push(Seg::new(info.country.clone(), Tone::Dim));
            }
            lines
        }
        None => vec![blank(), Seg::new("unavailable", Tone::Dim)],
    };
    WalletVm {
        title: "Steam Wallet — press any key to close".into(),
        lines,
    }
}
