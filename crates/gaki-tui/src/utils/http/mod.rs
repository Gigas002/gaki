//! Plain HTTP GETs for artwork and ProtonDB summaries, run on the shared
//! worker runtime ([`crate::app::worker`]) with one reused fetcher
//! (`gaki_core::web::fetch`).
//!
//! Callers are background threads, so blocking on the worker here never
//! stalls the UI.

use crate::app::worker;
use gaki_core::web::fetch::Fetcher;
use gaki_core::web::protondb;
use std::sync::OnceLock;
use std::time::Duration;

/// How long one request may take before it counts as failed.
const TIMEOUT: Duration = Duration::from_secs(20);

/// The shared fetcher (gaki user agent, [`TIMEOUT`]); `None` if it couldn't be
/// built, which makes every fetch a miss.
fn fetcher() -> Option<&'static Fetcher> {
    static FETCHER: OnceLock<Option<Fetcher>> = OnceLock::new();
    FETCHER.get_or_init(|| Fetcher::new(TIMEOUT).ok()).as_ref()
}

/// The body of a successful GET of `url`, or `None` on any failure
/// (network error, timeout, or a non-2xx status).
pub fn get(url: &str) -> Option<Vec<u8>> {
    let fetcher = fetcher()?;
    worker::global().block_on(fetcher.get(url))
}

/// `app_id`'s ProtonDB summary, or `None` when there is none or it can't be fetched.
pub fn protondb_summary(app_id: i32) -> Option<protondb::Summary> {
    let fetcher = fetcher()?;
    worker::global().block_on(protondb::summary(fetcher, app_id))
}

#[cfg(test)]
mod tests;
