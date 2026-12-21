//! Reading a theme file (`theme.toml`, or the one named with `--theme`) into the
//! design system's [`Theme`]: what a file may say is `gaki_tui_ui::tokens`'.
//!
//! The theme is read once at startup; a broken file refuses to start, naming the
//! problem, like the key bindings.

use std::fmt;
use std::path::{Path, PathBuf};

use gaki_tui_ui::tokens::{Theme, ThemeFile};

#[cfg(test)]
mod tests;

/// A theme file that can't be used.
#[derive(Debug)]
pub struct ThemeError {
    /// The file.
    pub path: PathBuf,
    /// What's wrong with it.
    pub message: String,
}

impl fmt::Display for ThemeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path.display(), self.message)
    }
}

impl std::error::Error for ThemeError {}

/// Parse a theme file's text over the defaults.
pub fn parse(text: &str) -> Result<Theme, String> {
    let file: ThemeFile = toml::from_str(text).map_err(|e| e.to_string())?;
    Theme::from_file(file)
}

/// Read the theme at `path`. A missing file is the default theme unless `required` (it
/// was asked for by name).
pub fn load(path: &Path, required: bool) -> Result<Theme, ThemeError> {
    let error = |message: String| ThemeError {
        path: path.to_path_buf(),
        message,
    };
    match std::fs::read_to_string(path) {
        Ok(text) => parse(&text).map_err(error),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => Ok(Theme::default()),
        Err(e) => Err(error(e.to_string())),
    }
}
