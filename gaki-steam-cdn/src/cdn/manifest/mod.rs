// Based on steam-cdn (Apache-2.0), modified by Aurelia and gaki; see README.md.
use bytes::{Buf, Bytes};
use error::ManifestError;
use file::{ChunkData, ManifestFile};
use gaki_steam_vent_proto::{
    content_manifest::{ContentManifestMetadata, ContentManifestPayload},
    protobuf::Message,
};
use std::sync::Arc;
use std::{io::Cursor, str};
use zip::ZipArchive;

use super::inner::InnerClient;
use crate::{crypto::aes256, utils::base64::base64_decode};

/// Largest unzipped manifest read. The biggest real ones are tens of MB.
const MAX_MANIFEST: usize = 512 * 1024 * 1024;

pub mod error;
pub mod file;

const PROTOBUF_PAYLOAD_MAGIC: u32 = 0x71F617D0;
const PROTOBUF_METADATA_MAGIC: u32 = 0x1F4812BE;

/// A depot manifest: the files of one depot version and their chunks.
#[derive(Debug)]
pub struct DepotManifest {
    app_id: u32,
    depot_id: u32,
    manifest_gid: u64,
    creatime_time: u32,
    filenames_encrypted: bool,
    original_size: u64,
    compressed_size: u64,
    files: Vec<ManifestFile>,
}

impl DepotManifest {
    /// The app the depot belongs to.
    pub fn app_id(&self) -> u32 {
        self.app_id
    }

    /// The depot.
    pub fn depot_id(&self) -> u32 {
        self.depot_id
    }

    /// The manifest's ID (its version of the depot).
    pub fn manifest_gid(&self) -> u64 {
        self.manifest_gid
    }

    /// When the manifest was created, as a Unix time.
    pub fn creatime_time(&self) -> u32 {
        self.creatime_time
    }

    /// Whether the file names are still encrypted.
    pub fn filenames_encrypted(&self) -> bool {
        self.filenames_encrypted
    }

    /// The depot's size, uncompressed.
    pub fn original_size(&self) -> u64 {
        self.original_size
    }

    /// The depot's size as downloaded.
    pub fn compressed_size(&self) -> u64 {
        self.compressed_size
    }

    /// The files.
    pub fn files(&self) -> &Vec<ManifestFile> {
        &self.files
    }

    /// Decrypt the file names and link targets with the depot's `key`, if they are
    /// encrypted.
    pub fn decrypt_filenames(&mut self, key: [u8; 32]) -> Result<(), ManifestError> {
        if self.filenames_encrypted {
            for file in &mut self.files {
                file.filename = decrypt_name(&file.filename, key)?;
                if !file.linktarget.is_empty() {
                    file.linktarget = decrypt_name(&file.linktarget, key)?;
                }
            }
            self.filenames_encrypted = false;
        }
        Ok(())
    }

    pub(crate) fn deserialize(
        client: Arc<InnerClient>,
        app_id: u32,
        depot_id: u32,
        manifest_gid: u64,
        data: &[u8],
    ) -> Result<Self, ManifestError> {
        let (payload, metadata) = parse_sections(data)?;

        let final_depot_id = metadata.as_ref().map(|m| m.depot_id()).unwrap_or(depot_id);
        let final_manifest_gid = metadata
            .as_ref()
            .map(|m| m.gid_manifest())
            .unwrap_or(manifest_gid);
        let final_creation_time = metadata.as_ref().map(|m| m.creation_time()).unwrap_or(0);
        let final_filenames_encrypted = metadata
            .as_ref()
            .map(|m| m.filenames_encrypted())
            .unwrap_or(false);
        let final_original_size = metadata.as_ref().map(|m| m.cb_disk_original()).unwrap_or(0);
        let final_compressed_size = metadata
            .as_ref()
            .map(|m| m.cb_disk_compressed())
            .unwrap_or(0);

        Ok(Self {
            app_id,
            depot_id: final_depot_id,
            manifest_gid: final_manifest_gid,
            creatime_time: final_creation_time,
            filenames_encrypted: final_filenames_encrypted,
            original_size: final_original_size,
            compressed_size: final_compressed_size,
            files: payload
                .mappings
                .into_iter()
                .map(|map| ManifestFile {
                    inner: client.clone(),
                    app_id,
                    depot_id: final_depot_id,
                    filename: map.filename().to_string(),
                    size: map.size(),
                    flags: map.flags(),
                    sha_filename: map.sha_filename().to_vec(),
                    sha_content: map.sha_content().to_vec(),
                    chunks: map
                        .chunks
                        .iter()
                        .map(|chunk| ChunkData {
                            sha: chunk.sha().to_vec(),
                            crc: chunk.crc(),
                            offset: chunk.offset(),
                            original_size: chunk.cb_original(),
                            compressed_size: chunk.cb_compressed(),
                        })
                        .collect::<Vec<ChunkData>>(),
                    linktarget: map.linktarget().to_string(),
                })
                .collect::<Vec<ManifestFile>>(),
        })
    }
}

/// The payload and, when present, the metadata of a manifest: a zip holding
/// them, Steam's magic-framed sections, or a bare payload.
pub(crate) fn parse_sections(
    data: &[u8],
) -> Result<(ContentManifestPayload, Option<ContentManifestMetadata>), ManifestError> {
    let buffer;
    let is_zip = data.len() > 2 && data[0] == 0x50 && data[1] == 0x4B;

    let raw_data = if is_zip {
        let cursor = Cursor::new(data);
        match ZipArchive::new(cursor) {
            Ok(mut archive) if !archive.is_empty() => {
                // The archive can claim any size: read at most MAX_MANIFEST.
                if let Ok(file) = archive.by_index(0) {
                    match crate::utils::lzma::read_bounded(file, MAX_MANIFEST) {
                        Ok(read) => {
                            buffer = read;
                            &buffer[..]
                        }
                        Err(_) => data,
                    }
                } else {
                    data
                }
            }
            _ => data,
        }
    } else {
        data
    };

    let mut bytes = Bytes::from(raw_data.to_vec());
    let mut payload = None;
    let mut metadata = None;

    // Try parsing using the magic-wrapped sequence first
    if raw_data.len() > 8
        && u32::from_le_bytes(raw_data[0..4].try_into().unwrap()) == PROTOBUF_PAYLOAD_MAGIC
    {
        while bytes.remaining() >= 8 {
            let magic = bytes.get_u32_le();
            let len = bytes.get_u32_le() as usize;

            if bytes.remaining() < len {
                break;
            }

            let body = bytes.copy_to_bytes(len);
            if magic == PROTOBUF_PAYLOAD_MAGIC {
                payload = ContentManifestPayload::parse_from_bytes(&body).ok();
            } else if magic == PROTOBUF_METADATA_MAGIC {
                metadata = ContentManifestMetadata::parse_from_bytes(&body).ok();
            }
        }
    }

    if payload.is_none() {
        // Fallback: a bare payload, after an 8- or 4-byte header or none
        let offset = if raw_data.len() > 8 && raw_data[8] == 0x0A {
            8
        } else if raw_data.len() > 4 && raw_data[4] == 0x0A {
            4
        } else {
            0
        };

        payload = Some(ContentManifestPayload::parse_from_bytes(
            &raw_data[offset..],
        )?);
    }

    let payload = payload.expect("parsed above when the framing had none");
    Ok((payload, metadata))
}

/// An encrypted file name or link target: base64 of Steam's AES format.
pub(crate) fn decrypt_name(text: &str, key: [u8; 32]) -> Result<String, ManifestError> {
    let mut encrypted = base64_decode(text.as_bytes())?;
    let plain = aes256::decrypt_cbc_with_iv_extraction(&mut encrypted[..], key)?;
    Ok(str::from_utf8(&plain)?.to_string())
}

#[cfg(test)]
mod tests;
