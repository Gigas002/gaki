//! The library window's screens and overlays, each in three parts (ARCHITECTURE.md
//! §4.1): its state and what keys do (`mod.rs`), a pure `view_model::build` from that
//! state to plain values, and a pure `view::draw` from those values to the frame.

pub mod account;
pub mod achievements;
pub mod actions;
#[cfg(feature = "versioning")]
pub mod branches;
#[cfg(feature = "social")]
pub mod chat;
#[cfg(feature = "cloud")]
pub mod cloud;
#[cfg(feature = "collections")]
pub mod collections;
#[cfg(any(feature = "install", feature = "social"))]
pub mod confirm;
pub mod depots;
pub mod dlc;
#[cfg(feature = "social")]
pub mod friend_add;
#[cfg(feature = "social")]
pub mod friends;
pub mod game_config;
pub mod game_info;
pub mod help;
#[cfg(feature = "install")]
pub mod install_picker;
#[cfg(feature = "install")]
pub mod installs;
#[cfg(feature = "inventory")]
pub mod inventory;
pub mod launch;
pub mod launch_targets;
pub mod library;
pub mod login;
#[cfg(feature = "market")]
pub mod market;
#[cfg(feature = "market")]
pub mod market_search;
pub mod proton;
#[cfg(feature = "install")]
pub mod relocate;
pub mod running;
pub mod settings;
#[cfg(feature = "store")]
pub mod shop;
#[cfg(feature = "store")]
pub mod store;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(feature = "social")]
pub mod user_profile;
#[cfg(feature = "versioning")]
pub mod versions;
#[cfg(feature = "inventory")]
pub mod wallet;
#[cfg(feature = "workshop")]
pub mod workshop;

use crate::keymap::{self, Actions, Key, OverlayAction};
use ratatui::crossterm::event::KeyCode;

/// The `[overlay]` action `key` runs; the arrow keys always move.
pub(crate) fn common(key: Key) -> Option<OverlayAction> {
    match key {
        k if k == Key::plain(KeyCode::Down) => Some(OverlayAction::Down),
        k if k == Key::plain(KeyCode::Up) => Some(OverlayAction::Up),
        k => keymap::get().overlay_action(k),
    }
}

/// The action `key` runs in overlay context `A`, in tab `group`.
pub(crate) fn own<A: Actions>(key: Key, group: Option<&str>) -> Option<A> {
    keymap::get().find(key, group)
}
