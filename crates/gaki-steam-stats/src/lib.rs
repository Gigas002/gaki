//! A game's achievements and stats on Steam, read-only: what the game defines (its schema,
//! with who may set what), and what an account has unlocked and counted.
//!
//! [`fetch`] asks Steam over a signed-in connection; [`Schema::parse`] also reads the
//! `UserGameStatsSchema_<appid>.bin` files the Steam client keeps. Nothing here can change
//! an achievement or a stat.

mod error;
mod fetch;
mod schema;
mod state;

pub use error::Error;
pub use fetch::{Rarity, fetch, icon_url, rarities, read};
pub use schema::{Achievement, Localized, Permission, Schema, Stat, StatKind};
pub use state::{StatValue, Unlock, UserStats};
