//! The theme in effect: the design system's tokens (`gaki_tui_ui::tokens`), installed
//! once at startup from the theme file (`crate::settings::theme`), and an accessor per
//! style so drawing code says `theme::dim()`.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use ratatui::style::Style;
use ratatui::widgets::Block;

pub use gaki_tui_ui::tokens::{Palette, Styles, Theme, Tone, Widgets, hex_color};

static THEME: OnceLock<Theme> = OnceLock::new();
static THEME_FILE: OnceLock<PathBuf> = OnceLock::new();

/// Put `theme` in effect. `file` is the one named with `--theme`, passed on
/// to the chat windows this TUI opens. Only the first call counts; it's made
/// once at startup, before anything draws.
pub fn install(theme: Theme, file: Option<PathBuf>) {
    let _ = THEME.set(theme);
    if let Some(file) = file {
        let _ = THEME_FILE.set(file);
    }
}

/// The theme file named with `--theme`, if one was.
pub fn file() -> Option<&'static Path> {
    THEME_FILE.get().map(PathBuf::as_path)
}

/// The theme in effect: the installed one, else the default.
pub fn get() -> &'static Theme {
    THEME.get_or_init(Theme::default)
}

/// The palette in effect, for a colour that isn't a whole style.
pub fn palette() -> &'static Palette {
    &get().palette
}

/// One accessor per style of [`Styles`], reading the theme in effect.
macro_rules! accessors {
    ($($name:ident)*) => {
        $(
            #[doc = concat!("The `", stringify!($name), "` style of the theme in effect (`Styles::", stringify!($name), "`).")]
            pub fn $name() -> Style {
                get().styles.$name
            }
        )*
    };
}

accessors! {
base
canvas
title
border
label
value
emphasis
dim
accent
heading
key
link
rule
cursor
selection
tab_active
tab_inactive
good
warning
status
item_installed
item_update
item_muted
disabled
item_failed
danger_border
danger_title
qr
}

/// A standard panel in the theme in effect (`gaki_tui_ui::atoms::panel::panel`).
pub fn panel(title: String) -> Block<'static> {
    gaki_tui_ui::atoms::panel::panel(get(), title)
}

/// A confirmation dialog's panel in the theme in effect.
pub fn danger_panel(title: String) -> Block<'static> {
    gaki_tui_ui::atoms::panel::danger_panel(get(), title)
}

/// A panel with no fill, so what's drawn under it (the artwork) shows.
pub fn transparent_panel(title: String) -> Block<'static> {
    gaki_tui_ui::atoms::panel::transparent_panel(get(), title)
}
