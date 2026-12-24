//! What an account has of a game's achievements and stats.

use crate::{Achievement, Schema, Stat, StatKind};
use gaki_steam_vent_proto::steammessages_clientserver_userstats::CMsgClientGetUserStatsResponse;
use std::collections::HashMap;

/// A game's schema and one account's state in it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UserStats {
    /// What the game defines.
    pub schema: Schema,
    /// Steam's checksum of the state, which a change has to be based on.
    pub crc: u32,
    values: HashMap<u32, u32>,
    unlock_times: HashMap<u32, Vec<u32>>,
}

/// An unlocked achievement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unlock {
    /// When, in Unix seconds, if Steam knows.
    pub time: Option<u32>,
}

/// A stat's value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum StatValue {
    /// Of a [`StatKind::Integer`].
    Integer(i32),
    /// Of the other kinds.
    Float(f32),
}

impl UserStats {
    /// The state in Steam's answer, with the schema already read from it.
    pub(crate) fn new(schema: Schema, response: &CMsgClientGetUserStatsResponse) -> Self {
        Self {
            schema,
            crc: response.crc_stats(),
            values: response
                .stats
                .iter()
                .map(|stat| (stat.stat_id(), stat.stat_value()))
                .collect(),
            unlock_times: response
                .achievement_blocks
                .iter()
                .map(|block| (block.achievement_id(), block.unlock_time.clone()))
                .collect(),
        }
    }

    /// The stat's 32 bits as Steam keeps them: an achievement bitfield, an integer or a
    /// float. `None` when the account has none stored.
    pub fn raw(&self, stat_id: u32) -> Option<u32> {
        self.values.get(&stat_id).copied()
    }

    /// Whether and when `achievement` was unlocked. Its bit counts as well as its time:
    /// Steam doesn't know a time for every unlock.
    pub fn unlock(&self, achievement: &Achievement) -> Option<Unlock> {
        let time = self
            .unlock_times
            .get(&achievement.stat_id)
            .and_then(|times| times.get(achievement.bit as usize))
            .copied()
            .filter(|time| *time != 0);
        let bit = self
            .raw(achievement.stat_id)
            .and_then(|bits| bits.checked_shr(achievement.bit))
            .is_some_and(|bits| bits & 1 == 1);
        (bit || time.is_some()).then_some(Unlock { time })
    }

    /// The value of `stat`: the schema's default when the account has none stored.
    pub fn value(&self, stat: &Stat) -> StatValue {
        match (stat.kind, self.raw(stat.id)) {
            (StatKind::Integer, Some(bits)) => StatValue::Integer(bits.cast_signed()),
            (StatKind::Integer, None) => StatValue::Integer(stat.default as i32),
            (_, Some(bits)) => StatValue::Float(f32::from_bits(bits)),
            (_, None) => StatValue::Float(stat.default as f32),
        }
    }
}

#[cfg(test)]
mod tests;
