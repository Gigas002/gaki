//! A game's ProtonDB rating, as the detail pane shows it.

use gaki_core::web::protondb::Summary;

/// A game's ProtonDB summary (`gaki_core::web::protondb`).
#[derive(Debug)]
pub struct ProtonData(Summary);

impl ProtonData {
    /// Fetch app `id`'s summary; `None` when there is none or it can't be fetched.
    pub fn get(id: i32) -> Option<Self> {
        crate::utils::http::protondb_summary(id).map(Self)
    }

    /// The rating as shown: "gold (score: 0.87)".
    pub fn format(self) -> String {
        format!("{} (score: {})", self.0.tier, self.0.score)
    }
}
