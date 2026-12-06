// Based on steam-cdn (Apache-2.0), modified by Aurelia and gaki; see README.md.
use futures::{StreamExt, stream::FuturesUnordered};
use itertools::Itertools;
use sha1::Digest;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{fmt::Write, sync::Arc};
use tokio::{
    io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt},
    sync::Semaphore,
};
use tracing;

use crate::{Error, cdn::inner::InnerClient};

/// Steam EDepotFileFlag::Executable bit.
pub const FLAG_EXECUTABLE: u32 = 32;

/// Steam EDepotFileFlag::Directory bit.
pub const FLAG_DIRECTORY: u32 = 64;

/// Steam EDepotFileFlag::Symlink bit.
pub const FLAG_SYMLINK: u32 = 512;

#[derive(Debug, Clone)]
pub struct ChunkData {
    pub(super) sha: Vec<u8>,
    pub(super) crc: u32,
    pub(super) offset: u64,
    pub(super) original_size: u32,
    pub(super) compressed_size: u32,
}

impl ChunkData {
    /// A chunk of `original_size` bytes with SHA-1 `sha`, for tests.
    #[cfg(test)]
    pub(crate) fn for_test(sha: Vec<u8>, original_size: u32) -> Self {
        Self {
            sha,
            crc: 0,
            offset: 0,
            original_size,
            compressed_size: 0,
        }
    }

    pub fn sha(&self) -> Vec<u8> {
        self.sha.clone()
    }

    pub fn id(&self) -> String {
        self.sha.iter().fold(String::new(), |mut output, b| {
            let _ = write!(output, "{b:02x}");
            output
        })
    }

    pub fn crc(&self) -> u32 {
        self.crc
    }

    pub fn offset(&self) -> u64 {
        self.offset
    }

    pub fn original_size(&self) -> u32 {
        self.original_size
    }

    pub fn compressed_size(&self) -> u32 {
        self.compressed_size
    }
}

/// A file (or directory, or link) in a depot manifest.
#[derive(Debug)]
pub struct ManifestFile {
    pub(super) inner: Arc<InnerClient>,
    pub(super) app_id: u32,
    pub(super) depot_id: u32,
    pub(super) filename: String,
    pub(super) size: u64,
    pub(super) flags: u32,
    pub(super) sha_filename: Vec<u8>,
    pub(super) sha_content: Vec<u8>,
    pub(super) chunks: Vec<ChunkData>,
    pub(super) linktarget: String,
}

impl ManifestFile {
    /// The path in the depot, with `/` separators.
    pub fn full_path(&self) -> String {
        self.filename
            .trim_matches(|c: char| c.is_whitespace() || c == '\0')
            .replace("\\", "/")
    }

    /// The directory part of the path.
    pub fn path(&self) -> String {
        let full_path = self.full_path();
        if let Some(pos) = full_path.rfind('/') {
            full_path[..pos].to_string()
        } else {
            full_path
        }
    }

    /// The file's name, without its directory.
    pub fn filename(&self) -> String {
        self.full_path()
            .rsplit("/")
            .next()
            .unwrap_or("")
            .to_string()
    }

    /// The size in bytes.
    pub fn size(&self) -> u64 {
        self.size
    }

    /// Steam's flags for the entry (see the `FLAG_*` constants).
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// The SHA-1 of the file's name.
    pub fn sha_filename(&self) -> Vec<u8> {
        self.sha_filename.clone()
    }

    /// The SHA-1 of the file's content.
    pub fn sha_content(&self) -> Vec<u8> {
        self.sha_content.clone()
    }

    /// The chunks the content is made of.
    pub fn chunks(&self) -> &Vec<ChunkData> {
        self.chunks.as_ref()
    }

    /// A link's target; empty for other entries.
    pub fn linktarget(&self) -> String {
        self.linktarget.clone()
    }

    /// Fetch this file's full content into memory. Symlink entries store
    /// their link target as chunk data, so they need content without a
    /// destination file on disk.
    pub async fn download_to_memory(&self, depot_key: [u8; 32]) -> Result<Vec<u8>, Error> {
        let mut buffer = vec![0u8; self.size as usize];
        for chunk in self
            .chunks()
            .iter()
            .sorted_by(|a, b| a.offset.cmp(&b.offset))
        {
            let data = self
                .inner
                .get_chunk(self.app_id, self.depot_id, depot_key, chunk)
                .await?;
            let offset = chunk.offset as usize;
            let end = offset.saturating_add(data.len()).min(buffer.len());
            if offset < end {
                buffer[offset..end].copy_from_slice(&data[..end - offset]);
            }
        }
        Ok(buffer)
    }

    /// Download into `target_path`, reusing matching chunks.
    ///
    /// `on_progress(bytes, reused)` fires per chunk.
    pub async fn download(
        &self,
        depot_key: [u8; 32],
        target_path: &std::path::Path,
        verify_mode: bool,
        abort_signal: Option<Arc<AtomicBool>>,
        limit: Option<Arc<Semaphore>>,
        on_progress: Option<ProgressFn>,
    ) -> Result<(), Error> {
        let _ = verify_mode;
        let semaphore = limit.unwrap_or_else(|| Arc::new(Semaphore::new(4)));

        let metadata_before = tokio::fs::metadata(target_path).await;
        let file_exists_before = metadata_before.is_ok();
        let current_len_before = metadata_before.map(|m| m.len()).unwrap_or(0);

        let mut out = tokio::fs::OpenOptions::new()
            .write(true)
            .create(true)
            // Existing bytes are kept: matching chunks are reused in place.
            .truncate(false)
            .open(target_path)
            .await
            .map_err(Error::Io)?;

        if current_len_before != self.size {
            out.set_len(self.size).await.map_err(Error::Io)?;
        }

        let mut tasks = self
            .chunks()
            .iter()
            .sorted_by(|&a, &b| a.offset.cmp(&b.offset))
            .map(|chunk_data| {
                let job = ChunkJob {
                    inner: self.inner.clone(),
                    app_id: self.app_id,
                    depot_id: self.depot_id,
                    depot_key,
                    chunk: chunk_data.clone(),
                    target_path: target_path.to_path_buf(),
                    // Only existing files hold chunks.
                    check_disk: file_exists_before,
                };
                AbortOnDrop(tokio::spawn(job.run(
                    semaphore.clone(),
                    abort_signal.clone(),
                    on_progress.clone(),
                )))
            })
            // Written as they arrive, each at its own offset: collecting in
            // file order would hold every chunk that finished behind a slow
            // one in memory, up to most of a large file.
            .collect::<FuturesUnordered<_>>();

        while let Some(result) = tasks.next().await {
            if abort_signal
                .as_ref()
                .is_some_and(|signal| signal.load(Ordering::Relaxed))
            {
                break;
            }
            let (offset, data) = result??;
            // Counted by the task on arrival.
            if let Some(data) = data {
                out.seek(tokio::io::SeekFrom::Start(offset))
                    .await
                    .map_err(Error::Io)?;
                out.write_all(&data).await.map_err(Error::Io)?;
            }
        }
        out.flush().await.map_err(Error::Io)?;

        self.apply_unix_mode(target_path).await?;

        Ok(())
    }

    pub(crate) async fn apply_unix_mode(&self, target_path: &std::path::Path) -> Result<(), Error> {
        use std::os::unix::fs::PermissionsExt;

        if self.flags & FLAG_EXECUTABLE == 0 {
            // Flagless depots: detect ELF/shebang content.
            let mut head = [0u8; 4];
            let looks_executable = match tokio::fs::File::open(target_path).await {
                Ok(mut f) => match f.read(&mut head).await {
                    Ok(n) => (n >= 4 && head == *b"\x7fELF") || (n >= 2 && head[..2] == *b"#!"),
                    Err(_) => false,
                },
                Err(_) => false,
            };
            if !looks_executable {
                return Ok(());
            }
        }
        let metadata = tokio::fs::metadata(target_path).await.map_err(Error::Io)?;
        let mut permissions = metadata.permissions();
        if permissions.mode() & 0o111 != 0 {
            return Ok(());
        }
        permissions.set_mode(permissions.mode() | 0o755);
        tokio::fs::set_permissions(target_path, permissions)
            .await
            .map_err(Error::Io)?;
        Ok(())
    }
}

/// `(bytes, reused_from_disk)` progress callback.
pub type ProgressFn = Arc<dyn Fn(u64, bool) + Send + Sync + 'static>;

/// Spawned task, aborted when dropped.
struct AbortOnDrop<T>(tokio::task::JoinHandle<T>);

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl<T> std::future::Future for AbortOnDrop<T> {
    type Output = Result<T, tokio::task::JoinError>;

    fn poll(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Self::Output> {
        std::pin::Pin::new(&mut self.0).poll(cx)
    }
}

/// One chunk: reuse or fetch.
struct ChunkJob {
    inner: Arc<InnerClient>,
    app_id: u32,
    depot_id: u32,
    depot_key: [u8; 32],
    chunk: ChunkData,
    target_path: std::path::PathBuf,
    check_disk: bool,
}

impl ChunkJob {
    /// `(offset, None)` when reused or aborted.
    async fn run(
        self,
        semaphore: Arc<Semaphore>,
        abort_signal: Option<Arc<AtomicBool>>,
        on_progress: Option<ProgressFn>,
    ) -> Result<(u64, Option<Vec<u8>>), Error> {
        let aborted = || {
            abort_signal
                .as_ref()
                .is_some_and(|s| s.load(Ordering::Relaxed))
        };
        if aborted() {
            return Ok((self.chunk.offset, None));
        }
        let _permit = semaphore.acquire_owned().await?;
        if aborted() {
            return Ok((self.chunk.offset, None));
        }
        if self.check_disk && self.on_disk().await? {
            tracing::debug!("Verified chunk {}", self.chunk.id());
            if let Some(cb) = &on_progress {
                cb(self.chunk.original_size as u64, true);
            }
            return Ok((self.chunk.offset, None));
        }
        let data = self
            .inner
            .get_chunk(self.app_id, self.depot_id, self.depot_key, &self.chunk)
            .await?;
        // On arrival, not in file order.
        if let Some(cb) = &on_progress {
            cb(data.len() as u64, false);
        }
        Ok((self.chunk.offset, Some(data)))
    }

    /// Whether the bytes on disk match.
    async fn on_disk(&self) -> Result<bool, Error> {
        let Ok(mut file) = tokio::fs::File::open(&self.target_path).await else {
            return Ok(false);
        };
        let len = file.metadata().await.map(|m| m.len()).unwrap_or(0);
        if len < self.chunk.offset + self.chunk.original_size as u64 {
            return Ok(false);
        }
        file.seek(tokio::io::SeekFrom::Start(self.chunk.offset))
            .await
            .map_err(Error::Io)?;
        let mut buffer = vec![0u8; self.chunk.original_size as usize];
        if file.read_exact(&mut buffer).await.is_err() {
            return Ok(false);
        }
        let matches = sha1::Sha1::digest(&buffer).as_slice() == self.chunk.sha.as_slice();
        if !matches {
            tracing::warn!("Corruption detected in chunk {}", self.chunk.id());
        }
        Ok(matches)
    }
}
