//! Plain HTTP requests for public files (artwork, ProtonDB summaries): GETs, downloads
//! to a new file, HEAD probes.

use anyhow::{Context, Result, bail};
use std::path::Path;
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

    /// Download `url` into `path`, which must not exist yet (an existing file is an
    /// error, never overwritten). Retries as [`crate::core::net::send_with_retry`] does;
    /// a failed write removes the partial file.
    pub async fn save_new(&self, url: &str, path: &Path) -> Result<()> {
        use tokio::io::AsyncWriteExt;
        if tokio::fs::try_exists(path).await.unwrap_or(false) {
            bail!("{} already exists", path.display());
        }
        let response =
            crate::core::net::send_with_retry(&self.client, self.client.get(url)).await?;
        if !response.status().is_success() {
            bail!("{url}: HTTP {}", response.status());
        }
        let bytes = response
            .bytes()
            .await
            .context("failed reading image bytes")?;
        let mut file = tokio::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)
            .await
            .with_context(|| format!("failed creating {}", path.display()))?;
        if let Err(e) = file.write_all(&bytes).await {
            drop(file);
            let _ = tokio::fs::remove_file(path).await;
            return Err(e).with_context(|| format!("failed writing {}", path.display()));
        }
        Ok(())
    }

    /// The HTTP status of a HEAD of each of `urls`, eight at a time, in order; `None`
    /// where the request failed.
    pub async fn head_statuses(&self, urls: &[String]) -> Vec<Option<u16>> {
        let mut statuses = vec![None; urls.len()];
        let indices: Vec<usize> = (0..urls.len()).collect();
        for chunk in indices.chunks(8) {
            let mut set = tokio::task::JoinSet::new();
            for &i in chunk {
                let client = self.client.clone();
                let url = urls[i].clone();
                set.spawn(async move {
                    let status = crate::core::net::send_with_retry(&client, client.head(&url))
                        .await
                        .ok()
                        .map(|r| r.status().as_u16());
                    (i, status)
                });
            }
            while let Some(Ok((i, status))) = set.join_next().await {
                statuses[i] = status;
            }
        }
        statuses
    }
}

/// The body of the first of `urls` that answers with a success, through a default
/// client (no user agent of gaki's, no timeout); `Ok(None)` when none does. A body that
/// fails to read is an error.
pub async fn first_found(urls: impl IntoIterator<Item = String>) -> Result<Option<Vec<u8>>> {
    gaki_steam_vent::install_crypto_provider();
    for url in urls {
        match reqwest::get(&url).await {
            Ok(resp) if resp.status().is_success() => {
                let bytes = resp.bytes().await.context("failed reading image bytes")?;
                return Ok(Some(bytes.to_vec()));
            }
            _ => continue,
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests;
