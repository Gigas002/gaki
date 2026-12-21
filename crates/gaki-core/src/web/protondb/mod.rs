//! ProtonDB's community summary of how well a game runs through Proton.

use serde::Deserialize;

use super::fetch::Fetcher;

/// Where ProtonDB serves its summaries, one `<app id>.json` each.
pub const API: &str = "https://www.protondb.com/api/v1/reports/summaries";

/// A game's ProtonDB summary. Every field must be there: a response missing one isn't
/// taken as a summary.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    /// The rating tier: `platinum`, `gold`, `silver`, `bronze`, `borked`, ….
    pub tier: String,
    /// The score behind the tier, from 0 to 1.
    pub score: f32,
    /// How sure ProtonDB is of the tier: `strong`, `good`, `moderate`, ….
    pub confidence: String,
    /// The number of reports.
    pub total: i32,
    /// The tier of recent reports.
    pub trending_tier: String,
    /// The best tier any report gave.
    pub best_reported_tier: String,
}

/// The summary's address for `app_id`.
pub fn url(app_id: i32) -> String {
    format!("{API}/{app_id}.json")
}

/// The summary in a response `body`, or `None` when it isn't one.
pub fn parse(body: &[u8]) -> Option<Summary> {
    serde_json::from_slice(body).ok()
}

/// `app_id`'s summary, or `None` when ProtonDB has none or can't be reached.
pub async fn summary(fetcher: &Fetcher, app_id: i32) -> Option<Summary> {
    parse(&fetcher.get(&url(app_id)).await?)
}

#[cfg(test)]
mod tests;
