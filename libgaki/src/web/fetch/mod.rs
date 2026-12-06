//! Plain HTTP GETs of public files (artwork, ProtonDB summaries) with one reused client.

use std::time::Duration;

/// A client for plain GETs: gaki's user agent and a timeout per request.
pub struct Fetcher {
    client: reqwest::Client,
}

impl Fetcher {
    /// A fetcher whose requests fail after `timeout`.
    pub fn new(timeout: Duration) -> anyhow::Result<Self> {
        Ok(Self {
            client: crate::core::net::http_client(timeout)?,
        })
    }

    /// The body of a successful GET of `url`, or `None` on any failure
    /// (network error, timeout, or a non-2xx status).
    pub async fn get(&self, url: &str) -> Option<Vec<u8>> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .ok()?
            .error_for_status()
            .ok()?;
        response.bytes().await.ok().map(|b| b.to_vec())
    }
}

#[cfg(test)]
mod tests;
