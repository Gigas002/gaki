//! The theme's tokens: the named colours ([`Palette`]), the named styles built from
//! them ([`Styles`]), the looks that aren't colours ([`Widgets`]), and a whole
//! [`Theme`]. The defaults are Steam's dark look: navy panels on a near-black canvas, a
//! light-blue accent, soft blue borders, and light blue-grey text.
//!
//! A theme file changes any of it ([`ThemeFile`], applied by [`Theme::from_file`]):
//!
//! - `[palette]`: the named colours the default styles are built from.
//! - `[styles]`: every named style, e.g. `selection = { fg = "#000000", bg =
//!   "accent", bold = true }`. A style lists only what it changes; a colour is
//!   a palette name or a hex string.
//! - `[widgets]`: the panel border type and the list selection symbol.
//!
//! Colours are hex: `aarrggbb` or `rrggbb` (alpha `ff`), `#` optional.
//! Terminals have no alpha, so `00` is transparent (the terminal's own
//! colour), `ff` is the colour as given, and anything between is mixed toward
//! black.

use ratatui::style::{Color, Modifier, Style};
use ratatui::widgets::BorderType;
use serde::Deserialize;

#[cfg(test)]
mod tests;

/// Declares the palette: the [`Palette`] struct, its defaults, and the file's
/// `[palette]` table.
macro_rules! palette {
    ($($(#[doc = $doc:literal])* $name:ident = $r:literal, $g:literal, $b:literal;)*) => {
        /// The named colours. The default styles are built from these, and a
        /// style in the theme file can name them.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Palette {
            $($(#[doc = $doc])* pub $name: Color,)*
        }

        impl Default for Palette {
            fn default() -> Self {
                Self { $($name: Color::Rgb($r, $g, $b),)* }
            }
        }

        /// A theme file's `[palette]` table: the colours it changes, as written.
        #[derive(Debug, Default, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct PaletteFile {
            $($name: Option<String>,)*
        }

        impl Palette {
            /// Every palette name, in file order.
            pub const NAMES: &[&str] = &[$(stringify!($name)),*];

            /// The colour called `name`, if it's a palette name.
            pub fn named(&self, name: &str) -> Option<Color> {
                match name {
                    $(stringify!($name) => Some(self.$name),)*
                    _ => None,
                }
            }

            fn apply(&mut self, file: PaletteFile) -> Result<(), String> {
                $(if let Some(text) = file.$name {
                    self.$name = parse_color(&text, None)
                        .map_err(|e| format!("palette.{}: {e}", stringify!($name)))?;
                })*
                Ok(())
            }
        }
    };
}

palette! {
    /// Panel background (Steam "store" navy).
    bg = 0x1b, 0x28, 0x38;
    /// Canvas behind the panels (darker navy).
    bg_dark = 0x10, 0x16, 0x1d;
    /// Primary accent: Steam's light blue.
    accent = 0x66, 0xc0, 0xf4;
    /// Brighter accent for key caps, cursors and links.
    accent_bright = 0x1a, 0x9f, 0xff;
    /// Panel borders.
    border = 0x3d, 0x5a, 0x73;
    /// Body text.
    text = 0xc6, 0xd4, 0xdf;
    /// Secondary, muted text.
    text_dim = 0x76, 0x8f, 0xa3;
    /// Installed, online, success (Steam green).
    online = 0x8f, 0xd4, 0x50;
    /// Updates, warnings, failures (amber).
    warn = 0xf2, 0xc1, 0x4e;
}

/// Declares the styles: the [`Styles`] struct, each one's default (built from
/// the palette `p`), the file's `[styles]` table, and an accessor function
/// per style.
macro_rules! styles {
    ($p:ident; $($(#[doc = $doc:literal])* $name:ident / $tone:ident = $default:expr;)*) => {
        /// A named style, as a value: what a view model says a piece of text is, for the
        /// view to draw in the theme's style of that name ([`Styles::of`]).
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum Tone {
            /// No style of its own: the surrounding one shows.
            Plain,
            $($(#[doc = $doc])* $tone,)*
        }

        /// Every named style.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub struct Styles {
            $($(#[doc = $doc])* pub $name: Style,)*
        }

        /// A theme file's `[styles]` table: the styles it changes, as written.
        #[derive(Debug, Default, Deserialize)]
        #[serde(deny_unknown_fields)]
        pub struct StylesFile {
            $($name: Option<StyleSpec>,)*
        }

        impl Styles {
            /// Every style name, in file order.
            pub const NAMES: &[&str] = &[$(stringify!($name)),*];

            /// The default styles over `palette`.
            pub fn from_palette($p: &Palette) -> Self {
                Self { $($name: $default,)* }
            }

            /// The style for `tone`; [`Tone::Plain`] is the empty style.
            pub fn of(&self, tone: Tone) -> Style {
                match tone {
                    Tone::Plain => Style::default(),
                    $(Tone::$tone => self.$name,)*
                }
            }

            /// The style called `name`, if there is one.
            pub fn named(&self, name: &str) -> Option<Style> {
                match name {
                    $(stringify!($name) => Some(self.$name),)*
                    _ => None,
                }
            }

            fn apply(&mut self, file: StylesFile, palette: &Palette) -> Result<(), String> {
                $(if let Some(spec) = file.$name {
                    self.$name = spec
                        .over(self.$name, palette)
                        .map_err(|e| format!("styles.{}: {e}", stringify!($name)))?;
                })*
                Ok(())
            }
        }
    };
}

fn fg(color: Color) -> Style {
    Style::default().fg(color)
}

fn on(fg: Color, bg: Color) -> Style {
    Style::default().fg(fg).bg(bg)
}

fn bold(style: Style) -> Style {
    style.add_modifier(Modifier::BOLD)
}

styles! { p;
    /// Text on a panel.
    base / Base = on(p.text, p.bg);
    /// The whole frame behind the panels.
    canvas / Canvas = on(p.text, p.bg_dark);
    /// Panel titles.
    title / Title = bold(on(p.accent, p.bg));
    /// Panel borders.
    border / Border = on(p.border, p.bg);
    /// Field labels in detail tables.
    label / Label = fg(p.accent);
    /// Field values and ordinary text.
    value / Value = fg(p.text);
    /// Emphasised text: names, headline values.
    emphasis / Emphasis = bold(fg(p.text));
    /// Muted text: counts, hints, inactive items.
    dim / Dim = fg(p.text_dim);
    /// Accent text: active values, highlights.
    accent / Accent = fg(p.accent);
    /// Headings: help sections, balances, defaults.
    heading / Heading = bold(fg(p.accent));
    /// Key caps in hints.
    key / Key = bold(fg(p.accent_bright));
    /// Links and live values (downloads, the running game).
    link / Link = fg(p.accent_bright);
    /// Separator lines inside a panel.
    rule / Rule = fg(p.border);
    /// The text cursor in input fields.
    cursor / Cursor = bold(fg(p.accent_bright));
    /// The selected row of a list or menu.
    selection / Selection = bold(on(p.bg_dark, p.accent));
    /// The active tab.
    tab_active / TabActive = bold(on(p.bg_dark, p.accent));
    /// Inactive tabs.
    tab_inactive / TabInactive = on(p.text_dim, p.bg);
    /// Good news: installed, online, done.
    good / Good = fg(p.online);
    /// Warnings: updates, things to look at.
    warning / Warning = fg(p.warn);
    /// Status lines under inputs (progress, errors).
    status / Status = fg(p.warn).add_modifier(Modifier::DIM);
    /// An installed game in the library.
    item_installed / ItemInstalled = fg(p.text);
    /// A game with an update.
    item_update / ItemUpdate = fg(p.warn);
    /// A game that isn't installed.
    item_muted / ItemMuted = fg(p.text_dim);
    /// Something switched off (a disabled DLC).
    disabled / Disabled = bold(fg(p.text_dim));
    /// A failed operation.
    item_failed / ItemFailed = bold(fg(p.warn));
    /// The border of a confirmation dialog.
    danger_border / DangerBorder = on(p.warn, p.bg);
    /// The title of a confirmation dialog.
    danger_title / DangerTitle = bold(on(p.warn, p.bg));
    /// The login QR code. Phones read dark modules on a light background
    /// best, so it doesn't follow the palette.
    qr / Qr = on(Color::Rgb(0, 0, 0), Color::Rgb(255, 255, 255));
}

/// Looks that aren't colours.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Widgets {
    /// Panel borders.
    pub border_type: BorderType,
    /// Drawn before the selected row of the game list.
    pub highlight_symbol: String,
}

impl Default for Widgets {
    fn default() -> Self {
        Self {
            border_type: BorderType::Rounded,
            highlight_symbol: "▶ ".to_string(),
        }
    }
}

/// A theme file's `[widgets]` table, as written.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WidgetsFile {
    border_type: Option<String>,
    highlight_symbol: Option<String>,
}

impl Widgets {
    fn apply(&mut self, file: WidgetsFile) -> Result<(), String> {
        if let Some(name) = file.border_type {
            self.border_type = match name.as_str() {
                "plain" => BorderType::Plain,
                "rounded" => BorderType::Rounded,
                "double" => BorderType::Double,
                "thick" => BorderType::Thick,
                _ => {
                    return Err(format!(
                        "widgets.border_type: `{name}` isn't one of plain, rounded, double, thick"
                    ));
                }
            };
        }
        if let Some(symbol) = file.highlight_symbol {
            self.highlight_symbol = symbol;
        }
        Ok(())
    }
}

/// One style in the file. Only what's given changes; a modifier set to
/// `false` is removed.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StyleSpec {
    fg: Option<String>,
    bg: Option<String>,
    bold: Option<bool>,
    dim: Option<bool>,
    italic: Option<bool>,
    underlined: Option<bool>,
    reversed: Option<bool>,
    crossed_out: Option<bool>,
}

impl StyleSpec {
    fn over(self, mut style: Style, palette: &Palette) -> Result<Style, String> {
        if let Some(text) = &self.fg {
            style = style.fg(parse_color(text, Some(palette)).map_err(|e| format!("fg: {e}"))?);
        }
        if let Some(text) = &self.bg {
            style = style.bg(parse_color(text, Some(palette)).map_err(|e| format!("bg: {e}"))?);
        }
        for (set, modifier) in [
            (self.bold, Modifier::BOLD),
            (self.dim, Modifier::DIM),
            (self.italic, Modifier::ITALIC),
            (self.underlined, Modifier::UNDERLINED),
            (self.reversed, Modifier::REVERSED),
            (self.crossed_out, Modifier::CROSSED_OUT),
        ] {
            style = match set {
                Some(true) => style.add_modifier(modifier),
                Some(false) => style.remove_modifier(modifier),
                None => style,
            };
        }
        Ok(style)
    }
}

/// A colour from the file: a palette name (when `palette` is given), or hex
/// `aarrggbb` / `rrggbb`, `#` optional.
fn parse_color(text: &str, palette: Option<&Palette>) -> Result<Color, String> {
    if let Some(color) = palette.and_then(|p| p.named(text)) {
        return Ok(color);
    }
    hex_color(text).ok_or_else(|| {
        let names = if palette.is_some() {
            "a palette name or "
        } else {
            ""
        };
        format!("`{text}` isn't a colour (use {names}hex `aarrggbb` or `rrggbb`)")
    })
}

/// Hex `aarrggbb` or `rrggbb` (opaque), `#` optional. Alpha `00` is the
/// terminal's own colour; a partial alpha is mixed toward black.
pub fn hex_color(text: &str) -> Option<Color> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let value = u32::from_str_radix(hex, 16).ok()?;
    let argb = match hex.len() {
        6 => 0xff00_0000 | value,
        8 => value,
        _ => return None,
    };
    let [a, r, g, b] = argb.to_be_bytes();
    if a == 0 {
        return Some(Color::Reset);
    }
    let mix = |c: u8| (u16::from(c) * u16::from(a) / 255) as u8;
    Some(Color::Rgb(mix(r), mix(g), mix(b)))
}

/// A theme file as written: what it changes in each table. Reading the file's text is
/// the frontend's job; [`Theme::from_file`] applies it.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThemeFile {
    #[serde(default)]
    palette: PaletteFile,
    #[serde(default)]
    styles: StylesFile,
    #[serde(default)]
    widgets: WidgetsFile,
}

/// A whole theme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Theme {
    /// The colours.
    pub palette: Palette,
    /// The styles, by tone.
    pub styles: Styles,
    /// The widgets' looks (borders, symbols).
    pub widgets: Widgets,
}

impl Default for Theme {
    fn default() -> Self {
        let palette = Palette::default();
        Self {
            styles: Styles::from_palette(&palette),
            palette,
            widgets: Widgets::default(),
        }
    }
}

impl Theme {
    /// The defaults with a theme file's changes. The palette is applied first, so
    /// the default styles follow it and the file's styles can name its colours.
    pub fn from_file(file: ThemeFile) -> Result<Self, String> {
        let mut palette = Palette::default();
        palette.apply(file.palette)?;
        let mut styles = Styles::from_palette(&palette);
        styles.apply(file.styles, &palette)?;
        let mut widgets = Widgets::default();
        widgets.apply(file.widgets)?;
        Ok(Self {
            palette,
            styles,
            widgets,
        })
    }
}
