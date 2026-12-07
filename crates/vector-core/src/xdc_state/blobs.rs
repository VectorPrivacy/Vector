//! Entries too large to ride a relay go to Blossom as encrypted parts (CORD-XDC §3): each part
//! is sealed like an attachment, with its own key and nonce carried inside the (encrypted) entry.

use std::sync::Arc;

use super::{BlobPart, EntryBody, Update};

/// The most one part holds, so common Blossom upload limits take it.
pub const PART_MAX: usize = 8 * 1024 * 1024;

/// Split `bytes` into parts of at most [`PART_MAX`].
pub fn parts_of(bytes: &[u8]) -> Vec<&[u8]> {
    bytes.chunks(PART_MAX).collect()
}

/// Encrypt and upload `updates`, returning the entry that names them.
pub async fn upload<S: crate::signer::VectorSigner + Clone>(signer: S, servers: Vec<String>, updates: &[Update]) -> Result<EntryBody, String> {
    if servers.is_empty() {
        return Err("no Blossom server to hold this update".into());
    }
    let bytes = serde_json::to_vec(updates).map_err(|e| e.to_string())?;
    let mut blobs = Vec::new();
    for part in parts_of(&bytes) {
        let params = crate::crypto::generate_encryption_params();
        let sealed = crate::crypto::encrypt_data(part, &params)?;
        let url = crate::blossom::upload_blob_with_failover(signer.clone(), servers.clone(), Arc::new(sealed), Some("application/octet-stream"), None).await?;
        blobs.push(BlobPart { url, key: params.key, nonce: params.nonce });
    }
    Ok(EntryBody::Blob { blobs, size: bytes.len() as u64 })
}

/// Download and open an entry's parts, refusing more than its declared size allows.
pub async fn download(blobs: &[BlobPart], size: u64) -> Result<Vec<Update>, crate::error::DownloadError> {
    use crate::error::DownloadError;
    if size as usize > super::SEND_UPDATE_MAX_SIZE * 4 || blobs.len() > (size as usize).div_ceil(PART_MAX).max(1) {
        return Err(DownloadError::Unusable("blob entry larger than it may be".into()));
    }
    let mut bytes: Vec<u8> = Vec::with_capacity(size as usize);
    for part in blobs {
        let a = crate::types::Attachment { url: part.url.clone(), key: part.key.clone(), nonce: part.nonce.clone(), ..Default::default() };
        let got = crate::VectorCore.download_attachment_within(&a, None, PART_MAX + 64).await?;
        bytes.extend_from_slice(&got);
    }
    if bytes.len() as u64 != size {
        return Err(DownloadError::Unusable("blob entry size mismatch".into()));
    }
    serde_json::from_slice(&bytes).map_err(|e| DownloadError::Unusable(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parts_cover_the_bytes_in_order() {
        let b = vec![7u8; PART_MAX * 2 + 5];
        let p = parts_of(&b);
        assert_eq!(p.iter().map(|p| p.len()).collect::<Vec<_>>(), [PART_MAX, PART_MAX, 5]);
        assert_eq!(p.concat(), b);
    }
}
