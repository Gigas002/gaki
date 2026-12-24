use gaki_steam_vent::NetworkError;

/// Why achievements or stats couldn't be read.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// A request to Steam failed.
    #[error("{method} failed")]
    Request {
        /// The request.
        method: &'static str,
        /// Why.
        source: NetworkError,
    },
    /// Steam has no stats for this app and account; the number is Steam's result code.
    #[error("Steam has no stats for app {app_id} (result {result})")]
    Refused {
        /// The app.
        app_id: u32,
        /// Steam's result code.
        result: i32,
    },
    /// The schema isn't binary KeyValues with a `stats` table.
    #[error("the stats schema can't be read: {0}")]
    Schema(String),
}
