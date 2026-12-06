//! Helpers: errors, events, paths, images, HTTP, the browser.

pub mod browser;
pub mod bytes;
/// The TUI's error type.
pub mod error;
/// Keys and ticks, from their own threads.
pub mod event;
pub mod http;
pub mod image;
/// Where the TUI's config, cache and icons are.
pub mod paths;
pub mod stateful;
pub mod xdg;
