//! Asking Steam.

use crate::{Error, Schema, UserStats};
use gaki_steam_vent::{Connection, ConnectionTrait};
use gaki_steam_vent_proto::steammessages_clientserver_userstats::{
    CMsgClientGetUserStats, CMsgClientGetUserStatsResponse,
};
use gaki_steam_vent_proto::steammessages_player_steamclient::{
    CPlayer_GetGameAchievements_Request, CPlayer_GetGameAchievements_Response,
};

/// Steam's `k_EResultOK`.
const OK: i32 = 1;

/// The schema of `app_id`, and the state of the connection's account in it.
pub async fn fetch(connection: &Connection, app_id: u32) -> Result<UserStats, Error> {
    let mut request = CMsgClientGetUserStats::new();
    request.set_game_id(u64::from(app_id));
    request.set_steam_id_for_user(u64::from(connection.steam_id()));
    let response: CMsgClientGetUserStatsResponse =
        connection
            .job(request)
            .await
            .map_err(|source| Error::Request {
                method: "ClientGetUserStats",
                source,
            })?;
    read(app_id, &response)
}

/// The schema and state in Steam's answer about `app_id`, as [`fetch`] reads it.
pub fn read(app_id: u32, response: &CMsgClientGetUserStatsResponse) -> Result<UserStats, Error> {
    tracing::debug!(
        app_id,
        result = response.eresult(),
        schema_bytes = response.schema().len(),
        stats = response.stats.len(),
        unlock_blocks = response.achievement_blocks.len(),
        "user stats"
    );
    if response.eresult() != OK {
        return Err(Error::Refused {
            app_id,
            result: response.eresult(),
        });
    }
    // A game without stats has no schema.
    let schema = match response.schema() {
        [] => Schema::default(),
        bytes => Schema::parse(bytes)?,
    };
    Ok(UserStats::new(schema, response))
}

/// How Steam presents an achievement, and how many players have it.
#[derive(Debug, Clone, PartialEq)]
pub struct Rarity {
    /// The name the game's code uses.
    pub api_name: String,
    /// The name shown, in the language asked for.
    pub name: String,
    /// What it is for; may be empty for a hidden one.
    pub description: String,
    /// Whether its description is hidden until it is unlocked.
    pub hidden: bool,
    /// The address of its icon once unlocked.
    pub icon: String,
    /// The address of its icon while locked.
    pub icon_locked: String,
    /// The share of players who have it, 0 to 100.
    pub global_percent: f32,
}

/// The achievements of `app_id` as its store and community pages show them, with texts in
/// `language` (Steam's name for it: `english`).
pub async fn rarities(
    connection: &Connection,
    app_id: u32,
    language: &str,
) -> Result<Vec<Rarity>, Error> {
    let mut request = CPlayer_GetGameAchievements_Request::new();
    request.set_appid(app_id);
    request.set_language(language.to_owned());
    let response: CPlayer_GetGameAchievements_Response = connection
        .service_method(request)
        .await
        .map_err(|source| Error::Request {
        method: "Player.GetGameAchievements",
        source,
    })?;
    Ok(response
        .achievements
        .iter()
        .map(|achievement| Rarity {
            api_name: achievement.internal_name().to_owned(),
            name: achievement.localized_name().to_owned(),
            description: achievement.localized_desc().to_owned(),
            hidden: achievement.hidden(),
            icon: icon_url(app_id, achievement.icon()),
            icon_locked: icon_url(app_id, achievement.icon_gray()),
            global_percent: achievement.player_percent_unlocked().parse().unwrap_or(0.0),
        })
        .collect())
}

/// The address of an achievement's icon file. An address stays as it is, and an empty name
/// stays empty.
pub fn icon_url(app_id: u32, icon: &str) -> String {
    if icon.is_empty() || icon.starts_with("http") {
        return icon.to_owned();
    }
    format!(
        "https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/{app_id}/{icon}"
    )
}

#[cfg(test)]
mod tests;
