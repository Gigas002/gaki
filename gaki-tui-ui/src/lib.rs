//! gaki-tui's design system: the look, from plain values, with no domain types.
//!
//! - [`tokens`]: the palette, the named styles and the widget looks that make a
//!   [`tokens::Theme`], with its defaults (Steam's dark look) and the shape of a theme
//!   file's overrides.
//! - [`atoms`]: the smallest pieces: panels, the selection marker, a centred area.
//! - [`molecules`]: pieces built from atoms: a paragraph in a panel, a one-line prompt.
//!
//! Everything takes the [`tokens::Theme`] to draw with; the frontend decides which one
//! is in effect.

pub mod atoms;
pub mod molecules;
pub mod tokens;
