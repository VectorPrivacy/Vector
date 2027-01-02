pub use vector_argon2id as argon2id;
pub mod batch_verify;
pub mod chachapoly;
pub mod nip44;
pub mod gate;
pub mod gcm;
pub mod guarded_key;
pub mod sha256;
pub mod stream;
pub use chachapoly::{wipe, wipe_vec};
pub use guarded_key::GuardedKey;

mod signer;
pub use signer::{GuardedSigner, WRAPS_PER_VAULT_READ};

use chachapoly::{ChaCha20Poly1305, NONCE_LEN, TAG_LEN};
use zeroize::Zeroize;

/// How an account's at-rest key is derived from its PIN or password. Stored as the `kdf`
/// settings row, in plaintext since it is needed before the key exists. No row is `Legacy`: the
/// fixed salt every account used before per-account salts. A label names a whole parameter set,
/// so a stored value can never ask for costs this build doesn't know.
#[derive(Clone, PartialEq, Eq)]
pub enum Kdf {
    Legacy,
    /// Argon2id, 150 MB, 10 passes, one lane, with this account's random salt.
    V2 { salt: [u8; 16] },
}

impl std::fmt::Debug for Kdf {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self { Kdf::Legacy => "Kdf::Legacy", Kdf::V2 { .. } => "Kdf::V2" })
    }
}

const KDF_V2_LABEL: &str = "argon2id-v2:";

impl Kdf {
    /// A new random salt, for any credential being set.
    pub fn fresh() -> Kdf {
        use rand::RngCore;
        let mut salt = [0u8; 16];
        rand::rngs::OsRng.fill_bytes(&mut salt);
        Kdf::V2 { salt }
    }

    /// The stored form, or `None` for `Legacy`, which is stored as no row.
    pub fn descriptor(&self) -> Option<String> {
        match self {
            Kdf::Legacy => None,
            Kdf::V2 { salt } => Some(format!("{KDF_V2_LABEL}{}", crate::simd::hex::bytes_to_hex_string(salt))),
        }
    }

    pub fn parse(stored: &str) -> Result<Kdf, String> {
        let Some(hex) = stored.strip_prefix(KDF_V2_LABEL) else {
            return Err("This account's key derivation is from a newer Vector; update to unlock it".to_string());
        };
        let salt = crate::simd::hex::hex_string_to_bytes_checked(hex)
            .and_then(|b| <[u8; 16]>::try_from(b).ok())
            .ok_or("This account's key derivation record is damaged")?;
        Ok(Kdf::V2 { salt })
    }

    /// The derivation of the account this work belongs to. An unreadable row is an error,
    /// never a quiet fall back to the legacy salt.
    pub fn of_account() -> Result<Kdf, String> {
        match crate::db::settings::get_sql_setting_strict("kdf")? {
            None => Ok(Kdf::Legacy),
            Some(stored) => Kdf::parse(&stored),
        }
    }

    pub fn is_legacy(&self) -> bool {
        matches!(self, Kdf::Legacy)
    }
}

/// Install the key an unlock derived under `kdf`, once it proves against this account and the
/// account still derives that way. Under a key change, so it can't interleave with an upgrade
/// another unlock is running: a key derived before that upgrade committed is refused, never
/// installed over the one the store moved to.
pub fn install_unlocked_key(key: &[u8; 32], kdf: &Kdf) -> Result<(), String> {
    let _change = gate::key_change()?;
    if Kdf::of_account()? != *kdf {
        return Err("This account's encryption changed while unlocking; enter your PIN again".to_string());
    }
    if !crate::db::at_rest::key_matches_account(key) {
        return Err("Incorrect password".to_string());
    }
    crate::state::ENCRYPTION_KEY.set(*key, &[]);
    Ok(())
}

/// Derive the 32-byte at-rest key from a PIN or password under `kdf` (Argon2id, 150 MB, 10
/// passes). Slow on purpose, so it runs off the async workers.
pub async fn derive_key(password: &str, kdf: &Kdf) -> [u8; 32] {
    let password = zeroize::Zeroizing::new(password.to_string());
    let kdf = kdf.clone();
    crate::rt::spawn_blocking(move || {
        let salt: &[u8] = match &kdf {
            Kdf::Legacy => b"vectorvectovectvecvev",
            Kdf::V2 { salt } => salt,
        };
        let mut output = [0u8; 32];
        let mut memory = Scratch::new(KDF_BLOCKS);
        let derived = argon2id::derive(password.as_bytes(), salt, KDF_PASSES, memory.as_mut(), &mut output);
        assert!(derived, "a 16-byte salt or longer");
        output
    }).await.unwrap()
}

/// 150 MB, in blocks of 1 KiB.
const KDF_BLOCKS: usize = 150_000;
const KDF_PASSES: u32 = 10;

/// Argon2's working memory (~150 MB), mapped for one derive and unmapped the moment it ends. From
/// the heap, malloc kept the freed block for seconds, as footprint, just as the unlocked app
/// began drawing.
struct Scratch {
    #[cfg(unix)]
    blocks: std::ptr::NonNull<argon2id::Block>,
    #[cfg(unix)]
    count: usize,
    #[cfg(not(unix))]
    blocks: Vec<argon2id::Block>,
}

impl Scratch {
    #[cfg(unix)]
    fn new(count: usize) -> Self {
        let layout = std::alloc::Layout::array::<argon2id::Block>(count).expect("fits the address space");
        // SAFETY: a fresh private anonymous mapping, owned by this value until its drop.
        let at = unsafe { libc::mmap(std::ptr::null_mut(), layout.size(), libc::PROT_READ | libc::PROT_WRITE, libc::MAP_PRIVATE | libc::MAP_ANON, -1, 0) };
        if at == libc::MAP_FAILED {
            std::alloc::handle_alloc_error(layout);
        }
        // The derive reads all over its memory, so most blocks miss the TLB at 4 KiB pages.
        #[cfg(any(target_os = "linux", target_os = "android"))]
        // SAFETY: advice about the mapping just made; a kernel without huge pages refuses it.
        unsafe {
            libc::madvise(at, layout.size(), libc::MADV_HUGEPAGE);
        }
        Self { blocks: std::ptr::NonNull::new(at.cast()).expect("a mapping is never null"), count }
    }

    #[cfg(not(unix))]
    fn new(count: usize) -> Self {
        let mut blocks = Vec::new();
        blocks.resize_with(count, || argon2id::Block::ZERO);
        Self { blocks }
    }
}

impl AsMut<[argon2id::Block]> for Scratch {
    fn as_mut(&mut self) -> &mut [argon2id::Block] {
        #[cfg(unix)]
        // SAFETY: the mapping holds `count` page-aligned, zero-filled blocks (plain u64 words),
        // and is borrowed mutably through this value alone.
        unsafe {
            std::slice::from_raw_parts_mut(self.blocks.as_ptr(), self.count)
        }
        #[cfg(not(unix))]
        &mut self.blocks
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // As words: one volatile write per byte would take as long as a pass.
        let memory = self.as_mut();
        let len = std::mem::size_of_val(memory);
        // SAFETY: the blocks are plain u64 words, exclusively borrowed.
        zeroize::Zeroize::zeroize(unsafe { std::slice::from_raw_parts_mut(memory.as_mut_ptr().cast::<u64>(), len / 8) });
        #[cfg(unix)]
        // SAFETY: the mapping is this value's alone, and nothing borrows it past here.
        unsafe {
            libc::munmap(self.blocks.as_ptr().cast(), len);
        }
    }
}

/// Seal `plaintext` as `nonce(12) || ciphertext || tag(16)` under a fresh nonce.
fn seal_framed(plaintext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, chachapoly::Error> {
    seal_framed_with(&ChaCha20Poly1305::new(key), plaintext)
}

fn seal_framed_with(cipher: &ChaCha20Poly1305, plaintext: &[u8]) -> Result<Vec<u8>, chachapoly::Error> {
    use rand::Rng;
    let nonce: [u8; NONCE_LEN] = rand::thread_rng().gen();
    let mut out = Vec::with_capacity(NONCE_LEN + plaintext.len() + TAG_LEN);
    out.extend_from_slice(&nonce);
    out.extend_from_slice(plaintext);
    let tag = cipher.seal_in_place(&nonce, &[], &mut out[NONCE_LEN..])?;
    out.extend_from_slice(&tag);
    Ok(out)
}

/// Open `nonce || ciphertext || tag`, leaving the plaintext at the front of the same allocation.
fn open_framed(framed: Vec<u8>, key: &[u8; 32]) -> Option<Vec<u8>> {
    open_framed_with(&ChaCha20Poly1305::new(key), framed)
}

fn open_framed_with(cipher: &ChaCha20Poly1305, mut framed: Vec<u8>) -> Option<Vec<u8>> {
    let len = cipher.open_framed_in_place(&mut framed).ok()?.len();
    framed.copy_within(NONCE_LEN..NONCE_LEN + len, 0);
    framed.truncate(len);
    Some(framed)
}

/// A value the vault key didn't open, tried under the key a PIN change just replaced: a read
/// that straddled the change can hold rows sealed under either.
fn open_hex_previous(hex_data: &str) -> Option<String> {
    crate::state::PREVIOUS_AT_REST_KEY.with_key(|key| open_hex(hex_data, key)).flatten()
}

/// How long a replaced at-rest key stays openable: past any read that straddled the change.
#[cfg(not(test))]
const PREVIOUS_GRACE: std::time::Duration = std::time::Duration::from_secs(5);
#[cfg(test)]
const PREVIOUS_GRACE: std::time::Duration = std::time::Duration::from_millis(200);
static PREVIOUS_GENERATION: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Keep `old` openable while the vault moves to its replacement. Called under a key change.
pub(crate) fn hold_previous_key(old: &[u8; 32]) {
    PREVIOUS_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    crate::state::PREVIOUS_AT_REST_KEY.set(*old, &[]);
}

/// Forget the held key once the grace has passed, unless a newer change has replaced it.
pub(crate) fn forget_previous_key_later() {
    let generation = PREVIOUS_GENERATION.load(std::sync::atomic::Ordering::SeqCst);
    let forget = move || {
        // Under a key change, so a newer PIN change can't hold its key between check and clear.
        let _change = gate::key_change();
        if PREVIOUS_GENERATION.load(std::sync::atomic::Ordering::SeqCst) == generation {
            crate::state::PREVIOUS_AT_REST_KEY.clear(&[]);
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(move || {
        std::thread::sleep(PREVIOUS_GRACE);
        forget();
    });
    #[cfg(target_arch = "wasm32")]
    // spawn-detached: wipes a process-wide vault slot, no account state.
    crate::rt::spawn(async move {
        crate::rt::time::sleep(PREVIOUS_GRACE).await;
        forget();
    });
}

/// Forget the held key now: the account is changing, or encryption is going off.
pub(crate) fn forget_previous_key() {
    PREVIOUS_GENERATION.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    crate::state::PREVIOUS_AT_REST_KEY.clear(&[]);
}

fn open_blob_previous(stored: &[u8]) -> Option<Vec<u8>> {
    crate::state::PREVIOUS_AT_REST_KEY.with_key(|key| decrypt_blob_with_key(stored, key).ok()).flatten()
}

/// Open a hex at-rest string into its plaintext, decrypting inside the decode buffer.
fn open_hex(hex_data: &str, key: &[u8; 32]) -> Option<String> {
    open_hex_with(&ChaCha20Poly1305::new(key), hex_data)
}

fn open_hex_with(cipher: &ChaCha20Poly1305, hex_data: &str) -> Option<String> {
    let plaintext = open_framed_with(cipher, crate::simd::hex::hex_string_to_bytes(hex_data))?;
    // SAFETY: at-rest text is UTF-8 when sealed, and Poly1305 authenticates it unchanged.
    Some(unsafe { String::from_utf8_unchecked(plaintext) })
}

/// Encrypt a string with an explicit key (ChaCha20-Poly1305), hex `nonce || ct || tag`.
pub fn encrypt_with_key(plaintext: &str, key: &[u8; 32]) -> Result<String, String> {
    let framed = seal_framed(plaintext.as_bytes(), key).map_err(|e| format!("Encryption failed: {}", e))?;
    Ok(crate::simd::hex::bytes_to_hex_string(&framed))
}

/// Decrypt a hex-encoded ChaCha20-Poly1305 ciphertext with an explicit key.
pub fn decrypt_with_key(hex_data: &str, key: &[u8; 32]) -> Result<String, String> {
    if hex_data.len() < 2 * NONCE_LEN {
        return Err("Ciphertext too short".to_string());
    }
    open_hex(hex_data, key).ok_or_else(|| "Decryption failed (wrong key or corrupted data)".to_string())
}

/// Check if encryption is enabled in the database.
///
/// Delegates to `state::resolve_encryption_enabled_from_db` — the single
/// source of truth that handles the missing-row case consistently. The
/// previous implementation defaulted to `false` on missing rows, which
/// silently disagreed with `init_encryption_enabled` (defaulted to `true`)
/// and silently mis-routed login flows after an account swap.
pub fn is_encryption_enabled() -> bool {
    crate::state::resolve_encryption_enabled_from_db()
}

/// Simple hex encode/decode (for crypto module internal use).
mod hex {
    pub fn encode(bytes: &[u8]) -> String {
        // SIMD hex encode (NEON/SSE2, fast-pathing 32/16-byte). Identical lowercase output to the
        // old per-byte format! loop, but it runs on every encrypt (ciphertext + nonce).
        crate::simd::hex::bytes_to_hex_string(bytes)
    }

    pub fn decode(hex: &str) -> Result<Vec<u8>, String> {
        if !hex.len().is_multiple_of(2) {
            return Err("Odd-length hex string".to_string());
        }
        // SIMD-validated decode (NEON/SSE2 in-register hex validation). Runs on every message read
        // (decrypt), so the recurring path stays fast; rejects non-hex like the old scalar loop.
        crate::simd::hex::hex_string_to_bytes_checked(hex)
            .ok_or_else(|| "Invalid hex character".to_string())
    }
}

// ============================================================================
// AES-256-GCM File Encryption (for NIP-96/Blossom attachments)
// ============================================================================

/// Parameters for AES-256-GCM file encryption (hex-encoded key + nonce).
#[derive(Debug)]
pub struct EncryptionParams {
    pub key: String,   // 32-byte key as hex
    pub nonce: String, // 16-byte nonce as hex (0xChat-compatible)
}

/// Generate random AES-256-GCM encryption parameters.
pub fn generate_encryption_params() -> EncryptionParams {
    use rand::Rng;
    let mut rng = rand::thread_rng();
    let mut key: [u8; 32] = rng.gen();
    let nonce: [u8; 16] = rng.gen();
    let params = EncryptionParams {
        key: hex::encode(&key),
        nonce: hex::encode(&nonce),
    };
    key.iter_mut().for_each(|b| *b = 0); // zeroize
    params
}

/// Parse an attachment key and 16-byte nonce from hex. `key_error` names a key of the
/// wrong length, as encryption and decryption have always reported it.
pub(crate) fn attachment_params(key_hex: &str, nonce_hex: &str, key_error: &str) -> Result<([u8; 32], [u8; 16]), String> {
    let mut key_bytes = hex::decode(key_hex).map_err(|e| format!("Invalid key: {}", e))?;
    let nonce_bytes = hex::decode(nonce_hex).map_err(|e| format!("Invalid nonce: {}", e))?;
    let key: Result<[u8; 32], _> = key_bytes.as_slice().try_into();
    key_bytes.zeroize();
    let key = key.map_err(|_| key_error.to_string())?;
    let nonce: [u8; 16] = nonce_bytes.try_into().map_err(|_| "Invalid nonce length".to_string())?;
    Ok((key, nonce))
}

/// Encrypt data with AES-256-GCM using a 16-byte nonce (0xChat-compatible).
pub fn encrypt_data(data: &[u8], params: &EncryptionParams) -> Result<Vec<u8>, String> {
    let (mut key, nonce) = attachment_params(&params.key, &params.nonce, "Invalid encryption key")?;
    // Room for the tag up front: appending it to an exact-size copy would reallocate
    // and move the whole ciphertext a second time.
    let mut buffer = Vec::with_capacity(data.len() + gcm::TAG_LEN);
    buffer.extend_from_slice(data);
    let tag = gcm::seal(&key, &nonce, &mut buffer);
    key.zeroize();
    buffer.extend_from_slice(&tag);
    Ok(buffer)
}

/// Decrypt data with AES-256-GCM using a 16-byte nonce (0xChat-compatible).
/// Input format: ciphertext || 16-byte auth tag.
pub fn decrypt_data(encrypted_data: &[u8], key_hex: &str, nonce_hex: &str) -> Result<Vec<u8>, String> {
    decrypt_data_owned(encrypted_data.to_vec(), key_hex, nonce_hex)
}

/// [`decrypt_data`] in place, for a caller that owns the ciphertext: the plaintext
/// comes back in the same allocation, so nothing the size of the file is copied.
pub fn decrypt_data_owned(data: Vec<u8>, key_hex: &str, nonce_hex: &str) -> Result<Vec<u8>, String> {
    open_attachment(data, key_hex, nonce_hex).map_err(|(e, _)| e)
}

/// [`decrypt_data_owned`], handing the bytes back as they came when they don't open: a caller
/// that names what it was served hashes them then, and never on the way to success.
pub fn open_attachment(mut data: Vec<u8>, key_hex: &str, nonce_hex: &str) -> Result<Vec<u8>, (String, Vec<u8>)> {
    if data.len() < gcm::TAG_LEN {
        let e = format!("Invalid Input: encrypted data too small ({} bytes, minimum 16 bytes required for authentication tag)", data.len());
        return Err((e, data));
    }
    let (mut key, nonce) = match attachment_params(key_hex, nonce_hex, "Invalid decryption key") {
        Ok(params) => params,
        Err(e) => return Err((e, data)),
    };
    let body = data.len() - gcm::TAG_LEN;
    let tag: [u8; gcm::TAG_LEN] = data[body..].try_into().unwrap();
    data.truncate(body);
    let opened = gcm::open_or_restore(&key, &nonce, &mut data, &tag);
    key.zeroize();
    match opened {
        Ok(()) => Ok(data),
        Err(_) => {
            data.extend_from_slice(&tag);
            Err(("aead::Error".to_string(), data))
        }
    }
}

/// Calculate SHA-256 hash of data, returned as hex string.
pub fn sha256_hex(data: &[u8]) -> String {
    hex::encode(&sha256::digest(data))
}

/// Identity basis for a RECEIVED attachment: the sender's `ox` (plaintext
/// hash) when provided — it's what enables honest cross-message dedup — else
/// a digest of nonce+url. Never the raw nonce: senders can and do reuse
/// nonces, which cross-bound DIFFERENT files to one identity (the "new image
/// renders as an old one" class). The upload URL is unique per ciphertext,
/// so the digest is collision-resistant even against nonce reuse. Nothing
/// honest ever writes a file under the digest name, so existence of one is
/// never proof of download — reuse decisions stay with the content-verified
/// download path.
pub fn attachment_identity_basis(ox: Option<&str>, nonce: &str, url: &str) -> String {
    match ox.filter(|h| !h.is_empty()) {
        Some(h) => h.to_string(),
        None => {
            let mut buf = Vec::with_capacity(nonce.len() + 1 + url.len());
            buf.extend_from_slice(nonce.as_bytes());
            buf.push(0);
            buf.extend_from_slice(url.as_bytes());
            sha256_hex(&buf)
        }
    }
}

/// Get MIME type from file extension.
pub fn mime_from_extension(ext: &str) -> &'static str {
    match ext.to_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "jxl" => "image/jxl",
        "avif" | "avifs" => "image/avif",
        "heic" => "image/heic",
        "heif" => "image/heif",
        "heics" => "image/heic-sequence",
        "heifs" => "image/heif-sequence",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        "ico" => "image/x-icon",
        "tiff" | "tif" => "image/tiff",
        "dng" => "image/x-adobe-dng",
        "cr2" => "image/x-canon-cr2",
        "nef" => "image/x-nikon-nef",
        "arw" => "image/x-sony-arw",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "mov" => "video/quicktime",
        "avi" => "video/x-msvideo",
        "mkv" => "video/x-matroska",
        "flv" => "video/x-flv",
        "wmv" => "video/x-ms-wmv",
        "mpg" | "mpeg" => "video/mpeg",
        "3gp" => "video/3gpp",
        "3g2" => "video/3gpp2",
        "ogv" => "video/ogg",
        "ts" => "video/mp2t",
        "mp3" => "audio/mpeg",
        "ogg" | "oga" => "audio/ogg",
        "wav" => "audio/wav",
        "flac" => "audio/flac",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "wma" => "audio/x-ms-wma",
        "opus" => "audio/opus",
        "pdf" => "application/pdf",
        "doc" => "application/msword",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "ppt" => "application/vnd.ms-powerpoint",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "odt" => "application/vnd.oasis.opendocument.text",
        "ods" => "application/vnd.oasis.opendocument.spreadsheet",
        "odp" => "application/vnd.oasis.opendocument.presentation",
        "rtf" => "application/rtf",
        "txt" => "text/plain",
        "md" => "text/markdown",
        "csv" => "text/csv",
        "json" => "application/json",
        "xml" => "application/xml",
        "yaml" | "yml" => "application/x-yaml",
        "toml" => "application/toml",
        "sql" => "application/sql",
        "zip" => "application/zip",
        "rar" => "application/vnd.rar",
        "7z" => "application/x-7z-compressed",
        "tar" => "application/x-tar",
        "gz" => "application/gzip",
        "bz2" => "application/x-bzip2",
        "xz" => "application/x-xz",
        "iso" => "application/x-iso9660-image",
        "dmg" => "application/x-apple-diskimage",
        "apk" => "application/vnd.android.package-archive",
        "jar" => "application/java-archive",
        "xdc" => "application/vnd.webxdc+zip",
        "obj" => "model/obj",
        "gltf" => "model/gltf+json",
        "glb" => "model/gltf-binary",
        "stl" => "model/stl",
        "dae" => "model/vnd.collada+xml",
        "js" => "text/javascript",
        "py" => "text/x-python",
        "rs" => "text/x-rust",
        "go" => "text/x-go",
        "java" => "text/x-java",
        "c" => "text/x-c",
        "cpp" => "text/x-c++",
        "cs" => "text/x-csharp",
        "rb" => "text/x-ruby",
        "php" => "text/x-php",
        "swift" => "text/x-swift",
        "html" | "htm" => "text/html",
        "css" => "text/css",
        "exe" => "application/x-msdownload",
        "msi" => "application/x-msi",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

/// Convert a MIME type to a file extension.
/// Falls back to using the MIME subtype when unknown.
pub fn extension_from_mime(mime: &str) -> String {
    match mime.trim().to_lowercase().as_str() {
        // Images
        "image/png" => "png",
        "image/jpeg" | "image/jpg" => "jpg",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "image/jxl" => "jxl",
        "image/avif" => "avif",
        "image/heic" => "heic",
        "image/heif" => "heif",
        "image/heic-sequence" => "heics",
        "image/heif-sequence" => "heifs",
        "image/svg+xml" => "svg",
        "image/bmp" | "image/x-ms-bmp" => "bmp",
        "image/x-icon" | "image/vnd.microsoft.icon" => "ico",
        "image/tiff" => "tiff",
        "image/x-adobe-dng" => "dng",
        "image/x-canon-cr2" => "cr2",
        "image/x-nikon-nef" => "nef",
        "image/x-sony-arw" => "arw",
        // Audio
        "audio/wav" | "audio/x-wav" | "audio/wave" => "wav",
        "audio/mp3" | "audio/mpeg" => "mp3",
        "audio/flac" => "flac",
        "audio/ogg" => "ogg",
        "audio/mp4" => "m4a",
        "audio/aac" | "audio/x-aac" => "aac",
        "audio/x-ms-wma" => "wma",
        "audio/opus" => "opus",
        // Video
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/quicktime" => "mov",
        "video/x-msvideo" => "avi",
        "video/x-matroska" => "mkv",
        "video/x-flv" => "flv",
        "video/x-ms-wmv" => "wmv",
        "video/mpeg" => "mpg",
        "video/3gpp" => "3gp",
        "video/3gpp2" => "3g2",
        "video/ogg" => "ogv",
        "video/mp2t" => "ts",
        // Documents
        "application/pdf" => "pdf",
        "application/msword" => "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
        "application/vnd.ms-excel" => "xls",
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet" => "xlsx",
        "application/vnd.ms-powerpoint" => "ppt",
        "application/vnd.openxmlformats-officedocument.presentationml.presentation" => "pptx",
        "application/vnd.oasis.opendocument.text" => "odt",
        "application/vnd.oasis.opendocument.spreadsheet" => "ods",
        "application/vnd.oasis.opendocument.presentation" => "odp",
        "application/rtf" => "rtf",
        // Text/Data
        "text/plain" => "txt",
        "text/markdown" => "md",
        "text/csv" => "csv",
        "application/json" => "json",
        "application/xml" | "text/xml" => "xml",
        "application/x-yaml" | "text/yaml" => "yaml",
        "application/toml" => "toml",
        "application/sql" => "sql",
        // Archives
        "application/zip" => "zip",
        "application/x-rar-compressed" | "application/vnd.rar" => "rar",
        "application/x-7z-compressed" => "7z",
        "application/x-tar" => "tar",
        "application/gzip" => "gz",
        "application/x-bzip2" => "bz2",
        "application/x-xz" => "xz",
        "application/x-iso9660-image" => "iso",
        "application/x-apple-diskimage" => "dmg",
        "application/vnd.android.package-archive" => "apk",
        "application/java-archive" => "jar",
        "application/vnd.webxdc+zip" => "xdc",
        // 3D
        "model/obj" => "obj",
        "model/gltf+json" => "gltf",
        "model/gltf-binary" => "glb",
        "model/stl" | "application/sla" => "stl",
        "model/vnd.collada+xml" => "dae",
        // Code
        "text/javascript" | "application/javascript" => "js",
        "text/typescript" | "application/typescript" => "ts",
        "text/x-python" | "application/x-python" => "py",
        "text/x-rust" => "rs",
        "text/x-go" => "go",
        "text/x-java" => "java",
        "text/x-c" => "c",
        "text/x-c++" => "cpp",
        "text/x-csharp" => "cs",
        "text/x-ruby" => "rb",
        "text/x-php" => "php",
        "text/x-swift" => "swift",
        // Web
        "text/html" => "html",
        "text/css" => "css",
        // Other
        "application/x-msdownload" | "application/x-dosexec" => "exe",
        "application/x-msi" => "msi",
        "application/x-font-ttf" | "font/ttf" => "ttf",
        "application/x-font-otf" | "font/otf" => "otf",
        "font/woff" => "woff",
        "font/woff2" => "woff2",
        // Fallback: the subtype, when it can be a file extension. The MIME string is the
        // sender's, and a Windows path separator in it would climb out of the download folder.
        _ => {
            let lower = mime.trim().to_lowercase();
            let sub = lower.split('/').nth(1).unwrap_or("");
            let safe = !sub.is_empty() && sub.len() <= 16 && sub.bytes().all(|b| b.is_ascii_alphanumeric());
            return if safe { sub.to_string() } else { "bin".to_string() };
        }
    }.to_string()
}

/// Sanitize a filename for safe filesystem use.
/// Strips path traversal, dangerous characters, and truncates to 64-char stem.
pub fn sanitize_filename(name: &str) -> String {
    let base = name.rsplit('/').next().unwrap_or(name);
    let base = base.rsplit('\\').next().unwrap_or(base);

    let sanitized: String = base.chars().filter(|c| {
        !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0')
    }).collect();

    let sanitized = sanitized.trim_matches(|c: char| c == '.' || c == ' ');

    if sanitized.is_empty() {
        return String::new();
    }

    if let Some(dot_pos) = sanitized.rfind('.') {
        let stem = &sanitized[..dot_pos];
        let ext = &sanitized[dot_pos..];
        if stem.len() > 64 {
            let truncated = &stem[..stem.floor_char_boundary(64)];
            return format!("{}{}", truncated, ext);
        }
    } else if sanitized.len() > 64 {
        let truncated = &sanitized[..sanitized.floor_char_boundary(64)];
        return truncated.to_string();
    }

    sanitized.to_string()
}

/// Resolve a unique filename in `dir`, appending `-1`, `-2`, etc. on collision.
///
/// If `dir/name` doesn't exist, returns it as-is. Otherwise increments a
/// counter on the stem: `photo.jpg` → `photo-1.jpg` → `photo-2.jpg` ...
pub fn resolve_unique_filename(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }

    let stem = std::path::Path::new(name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(name);
    let ext = std::path::Path::new(name)
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("");

    let mut counter = 1u32;
    loop {
        let suffixed = if ext.is_empty() {
            format!("{}-{}", stem, counter)
        } else {
            format!("{}-{}.{}", stem, counter, ext)
        };
        let candidate = dir.join(&suffixed);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

/// Format bytes into human-readable format (KB, MB, GB).
pub fn format_bytes(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    if bytes < KB as u64 {
        format!("{} B", bytes)
    } else if bytes < MB as u64 {
        format!("{:.1} KB", bytes as f64 / KB)
    } else if bytes < GB as u64 {
        format!("{:.1} MB", bytes as f64 / MB)
    } else {
        format!("{:.1} GB", bytes as f64 / GB)
    }
}

/// Returns true if the provided MIME type is an image/*.
pub fn is_image_mime(mime: &str) -> bool {
    mime.trim().starts_with("image/")
}

/// Convert a file extension to a MIME type, with an optional restriction to image/* types.
pub fn mime_from_extension_safe(extension: &str, image_only: bool) -> Result<String, String> {
    let mime = mime_from_extension(extension).to_string();
    if image_only && !is_image_mime(&mime) {
        return Err(mime);
    }
    Ok(mime)
}

/// Detect MIME type from file magic bytes.
/// Supports PNG, JPEG, GIF, WebP, TIFF, ICO, and SVG.
/// Returns "application/octet-stream" for unrecognized formats.
/// Every type [`mime_from_magic_bytes`] can name.
///
/// A consumer that judges media by its bytes needs to know what it can hope to
/// recognise: a mime absent from this list is a type it will fetch, fail to
/// identify, and be unable to answer for.
pub const RECOGNISED_MIMES: &[&str] = &[
    "image/png",
    "image/jpeg",
    "image/gif",
    "image/webp",
    "image/tiff",
    "image/x-icon",
    "image/svg+xml",
    "image/bmp",
    "image/jxl",
    "image/avif",
    "image/heic",
    "image/heif",
    "image/heic-sequence",
    "image/heif-sequence",
    "video/webm",
    "video/x-matroska",
    "video/quicktime",
    "video/3gpp",
    "video/3gpp2",
    "video/mp4",
];

/// If `bytes` is an animated image we must not re-encode, return its extension
/// (`"gif"`/`"webp"`/`"png"`); otherwise `None`. Biased toward detecting
/// animation: a false positive only skips stripping/compression, whereas a false
/// negative would flatten the animation to a still.
pub fn animated_format(bytes: &[u8]) -> Option<&'static str> {
    // GIF: any GIF may hold multiple frames.
    if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        return Some("gif");
    }
    // Animated WebP: RIFF....WEBP with a VP8X chunk whose animation flag (0x02)
    // is set, or an explicit ANIM chunk near the header.
    if bytes.len() >= 16 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        let vp8x_anim = bytes.len() >= 21 && &bytes[12..16] == b"VP8X" && bytes[20] & 0x02 != 0;
        let anim_chunk = bytes[..bytes.len().min(64)].windows(4).any(|w| w == b"ANIM");
        if vp8x_anim || anim_chunk {
            return Some("webp");
        }
    }
    // APNG: a PNG with an acTL chunk before the first IDAT.
    if bytes.len() >= 8 && &bytes[..8] == b"\x89PNG\r\n\x1a\n" && png_has_actl(bytes) {
        return Some("png");
    }
    None
}

/// Walk PNG chunks looking for `acTL` (animation control) before the first
/// `IDAT` — the marker that distinguishes an APNG from a plain PNG.
fn png_has_actl(bytes: &[u8]) -> bool {
    let mut off = 8; // past the 8-byte PNG signature
    while off + 8 <= bytes.len() {
        let len = u32::from_be_bytes([bytes[off], bytes[off + 1], bytes[off + 2], bytes[off + 3]]) as usize;
        match &bytes[off + 4..off + 8] {
            b"acTL" => return true,
            b"IDAT" => return false,
            _ => {}
        }
        off = off.saturating_add(12).saturating_add(len); // len(4) + type(4) + data + crc(4)
    }
    false
}

/// An animation's first frame as a PNG at its own size, so a page can swap one for the other
/// without its layout moving.
pub fn still_png(bytes: &[u8]) -> Result<Vec<u8>, String> {
    use image::ImageEncoder;
    let rgba = decode_image_bounded(bytes)?.into_rgba8();
    let mut out = Vec::new();
    image::codecs::png::PngEncoder::new_with_quality(&mut out, image::codecs::png::CompressionType::Fast, image::codecs::png::FilterType::Adaptive)
        .write_image(&rgba, rgba.width(), rgba.height(), image::ExtendedColorType::Rgba8)
        .map_err(|e| format!("still encode: {e}"))?;
    Ok(out)
}

/// A HEIF picture's mime from its `ftyp` brands: the major brand, then the compatible ones.
fn iso_picture(bytes: &[u8]) -> Option<&'static str> {
    let size = u32::from_be_bytes(bytes[..4].try_into().ok()?) as usize;
    let body = bytes.get(8..size.min(bytes.len()))?;
    let brands = std::iter::once(body.get(..4)?).chain(body.get(8..).unwrap_or(&[]).chunks_exact(4));
    let mut seen = None;
    for b in brands {
        let mime = match b {
            b"avif" | b"avis" | b"avio" => return Some("image/avif"),
            b"heic" | b"heix" | b"heim" | b"heis" => Some("image/heic"),
            b"hevc" | b"hevx" => Some("image/heic-sequence"),
            b"mif1" | b"mif2" => Some("image/heif"),
            b"msf1" => Some("image/heif-sequence"),
            _ => None,
        };
        // A specific brand outranks the generic one, and AV1 outranks HEVC.
        if mime.is_some() && (seen.is_none() || seen == Some("image/heif") || seen == Some("image/heif-sequence")) {
            seen = mime;
        }
    }
    seen
}

pub fn mime_from_magic_bytes(bytes: &[u8]) -> &'static str {
    if bytes.len() < 4 {
        return "application/octet-stream";
    }
    match bytes[0] {
        0x89 if bytes[1..4] == [0x50, 0x4E, 0x47] => "image/png",
        0xFF if bytes[1..3] == [0xD8, 0xFF] => "image/jpeg",
        0xFF if bytes[1] == 0x0A => "image/jxl",
        0x00 if bytes.len() >= 12 && bytes[1..12] == *b"\0\0\x0CJXL \r\n\x87\n" => "image/jxl",
        b'G' if bytes.len() >= 6 && (bytes[..6] == *b"GIF87a" || bytes[..6] == *b"GIF89a") => "image/gif",
        b'R' if bytes.len() > 12 && bytes[..4] == *b"RIFF" && bytes[8..12] == *b"WEBP" => "image/webp",
        0x49 if bytes[1..4] == [0x49, 0x2A, 0x00] => "image/tiff",
        0x4D if bytes[1..4] == [0x4D, 0x00, 0x2A] => "image/tiff",
        0x00 if bytes[1..4] == [0x00, 0x01, 0x00] => "image/x-icon",
        b'<' if bytes.starts_with(b"<?xml") || bytes.starts_with(b"<svg") => "image/svg+xml",
        b'B' if bytes[1] == b'M' => "image/bmp",
        // EBML: WebM and Matroska share it, so the DocType decides.
        0x1A if bytes[1..4] == [0x45, 0xDF, 0xA3] => {
            if bytes.len() >= 64 && bytes[..64].windows(4).any(|w| w == b"webm") {
                "video/webm"
            } else {
                "video/x-matroska"
            }
        }
        // ISO base media: the brand sits at offset 4, after a size field. HEIF pictures (AVIF,
        // HEIC) share the container, so their brands are read first.
        _ if bytes.len() >= 12 && bytes[4..8] == *b"ftyp" => match iso_picture(bytes) {
            Some(mime) => mime,
            None if &bytes[8..12] == b"qt  " => "video/quicktime",
            // i18n-exempt: 3GPP brand codes
            None if bytes[8..11] == *b"3gp" || bytes[8..12] == *b"3ge " || bytes[8..12] == *b"3gg " => "video/3gpp",
            None if bytes[8..11] == *b"3g2" => "video/3gpp2",
            None => "video/mp4",
        },
        _ => "application/octet-stream",
    }
}

// ============================================================================
// Conditional Encryption — maybe_encrypt / maybe_decrypt
// ============================================================================

/// Check if a string looks like encrypted content (hex-encoded ChaCha20 output).
/// Minimum (empty message): 12 + 0 + 16 = 28 bytes = 56 hex chars.
#[inline]
pub fn looks_encrypted(s: &str) -> bool {
    if s.len() < 56 { return false; }
    is_all_lowercase_hex(s.as_bytes())
}

/// NEON: check if all bytes are lowercase hex [0-9a-f].
#[cfg(target_arch = "aarch64")]
#[inline]
fn is_all_lowercase_hex(bytes: &[u8]) -> bool {
    use std::arch::aarch64::*;
    unsafe {
        let mut i = 0;
        while i + 16 <= bytes.len() {
            let chunk = vld1q_u8(bytes.as_ptr().add(i));
            let is_digit = vandq_u8(vcgeq_u8(chunk, vdupq_n_u8(b'0')),
                                    vcleq_u8(chunk, vdupq_n_u8(b'9')));
            let is_af = vandq_u8(vcgeq_u8(chunk, vdupq_n_u8(b'a')),
                                 vcleq_u8(chunk, vdupq_n_u8(b'f')));
            if vminvq_u8(vorrq_u8(is_digit, is_af)) == 0 { return false; }
            i += 16;
        }
        while i < bytes.len() {
            let b = bytes[i];
            if !matches!(b, b'0'..=b'9' | b'a'..=b'f') { return false; }
            i += 1;
        }
    }
    true
}

/// SSE2: check if all bytes are lowercase hex [0-9a-f].
#[cfg(target_arch = "x86_64")]
#[inline]
fn is_all_lowercase_hex(bytes: &[u8]) -> bool {
    use std::arch::x86_64::*;
    unsafe {
        let mut i = 0;
        while i + 16 <= bytes.len() {
            let chunk = _mm_loadu_si128(bytes.as_ptr().add(i) as *const __m128i);
            let is_digit = _mm_cmpeq_epi8(
                _mm_subs_epu8(_mm_sub_epi8(chunk, _mm_set1_epi8(b'0' as i8)), _mm_set1_epi8(9)),
                _mm_setzero_si128());
            let is_af = _mm_cmpeq_epi8(
                _mm_subs_epu8(_mm_sub_epi8(chunk, _mm_set1_epi8(b'a' as i8)), _mm_set1_epi8(5)),
                _mm_setzero_si128());
            if _mm_movemask_epi8(_mm_or_si128(is_digit, is_af)) != 0xFFFF { return false; }
            i += 16;
        }
        while i < bytes.len() {
            let b = bytes[i];
            if !matches!(b, b'0'..=b'9' | b'a'..=b'f') { return false; }
            i += 1;
        }
    }
    true
}

/// Scalar fallback for platforms without SIMD.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
#[inline]
fn is_all_lowercase_hex(bytes: &[u8]) -> bool {
    const IS_LOWER_HEX: [bool; 256] = {
        let mut t = [false; 256];
        t[b'0' as usize] = true; t[b'1' as usize] = true; t[b'2' as usize] = true;
        t[b'3' as usize] = true; t[b'4' as usize] = true; t[b'5' as usize] = true;
        t[b'6' as usize] = true; t[b'7' as usize] = true; t[b'8' as usize] = true;
        t[b'9' as usize] = true; t[b'a' as usize] = true; t[b'b' as usize] = true;
        t[b'c' as usize] = true; t[b'd' as usize] = true; t[b'e' as usize] = true;
        t[b'f' as usize] = true;
        t
    };
    bytes.iter().all(|&b| IS_LOWER_HEX[b as usize])
}

/// Decrypt a hex-encoded ChaCha20-Poly1305 ciphertext using ENCRYPTION_KEY vault.
/// If `password` is Some, derives a key from it instead.
pub async fn maybe_decrypt_inner(ciphertext: String, password: Option<String>) -> Result<String, ()> {
    let opened = if let Some(pass) = password {
        let Ok(kdf) = Kdf::of_account() else { return Err(()) };
        let mut key = derive_key(&pass, &kdf).await;
        let opened = open_hex(&ciphertext, &key);
        key.zeroize();
        opened
    } else {
        crate::state::ENCRYPTION_KEY.with_key(|key| open_hex(&ciphertext, key)).ok_or(())?
    };
    opened.or_else(|| open_hex_previous(&ciphertext)).ok_or(())
}

/// Conditionally decrypt content. Handles crash recovery — if decryption fails
/// on non-encrypted-looking content, returns it as-is.
pub async fn maybe_decrypt(input: String) -> Result<String, ()> {
    // Only lowercase hex of at least nonce+tag can be our ciphertext, so anything
    // else skips the vault read.
    if !looks_encrypted(&input) {
        return Ok(input);
    }
    if let Some(plaintext) = open_with_vault(&input) {
        return Ok(plaintext);
    }
    if crate::state::is_encryption_enabled_fast() { Err(()) } else { Ok(input) }
}

fn open_with_vault(hex_data: &str) -> Option<String> {
    let opened = crate::state::ENCRYPTION_KEY.with_key(|key| open_hex(hex_data, key)).flatten();
    opened.or_else(|| open_hex_previous(hex_data))
}

/// Opens many at-rest strings for one vault read and one key schedule, where
/// `maybe_decrypt` pays both per string (the vault read is nearly all of it). Sync, and the
/// opener cannot leave the closure, so the key never crosses an `await`.
pub fn open_batch<R>(f: impl FnOnce(&mut AtRestOpener) -> R) -> R {
    f(&mut AtRestOpener { cipher: None, loaded: false })
}

/// The per-string half of [`open_batch`]; the vault is read at the first ciphertext, so
/// a batch of plaintext rows never touches it.
pub struct AtRestOpener {
    cipher: Option<ChaCha20Poly1305>,
    loaded: bool,
}

impl AtRestOpener {
    fn cipher(&mut self) -> Option<&ChaCha20Poly1305> {
        if !self.loaded {
            self.loaded = true;
            crate::state::ENCRYPTION_KEY.with_key(|key| self.cipher = Some(ChaCha20Poly1305::new(key)));
        }
        self.cipher.as_ref()
    }

    /// `maybe_decrypt_text` for one string, sharing the batch's cipher: the plaintext, or the
    /// value unchanged when it is not ciphertext under the vault key.
    pub fn open_or_keep(&mut self, input: String) -> String {
        if !looks_encrypted(&input) {
            return input;
        }
        self.cipher().and_then(|c| open_hex_with(c, &input)).or_else(|| open_with_vault(&input)).unwrap_or(input)
    }

    /// `maybe_decrypt_blob` for one value, sharing the batch's cipher.
    pub fn open_blob_or_keep(&mut self, stored: &[u8]) -> Vec<u8> {
        if stored.len() == 32 {
            return stored.to_vec();
        }
        if stored.len() >= NONCE_LEN + TAG_LEN {
            if let Some(opened) = self.cipher().and_then(|c| open_framed_with(c, stored.to_vec())) {
                return opened;
            }
        }
        maybe_decrypt_blob(stored)
    }

    /// [`Self::open_blob_or_keep`] that opens a blob it owns in place: a failed open checks the
    /// tag before touching the buffer, so the fallbacks still see the stored bytes.
    pub fn open_blob_owned(&mut self, mut stored: Vec<u8>) -> Vec<u8> {
        if stored.len() == 32 {
            return stored;
        }
        if stored.len() >= NONCE_LEN + TAG_LEN {
            if let Some(c) = self.cipher() {
                if let Ok(len) = c.open_framed_in_place(&mut stored).map(|p| p.len()) {
                    stored.copy_within(NONCE_LEN..NONCE_LEN + len, 0);
                    stored.truncate(len);
                    return stored;
                }
            }
        }
        maybe_decrypt_blob(&stored)
    }

    /// `maybe_decrypt` for one string, sharing the batch's cipher.
    #[allow(clippy::result_unit_err)] // maybe_decrypt's own contract, which every caller already handles
    pub fn open(&mut self, input: String) -> Result<String, ()> {
        if !looks_encrypted(&input) {
            return Ok(input);
        }
        // The batch's cipher came from the vault at its first ciphertext; a PIN change since
        // can leave rows under the fresh key or the one it replaced.
        if let Some(plaintext) = self.cipher().and_then(|c| open_hex_with(c, &input)).or_else(|| open_with_vault(&input)) {
            return Ok(plaintext);
        }
        if crate::state::is_encryption_enabled_fast() { Err(()) } else { Ok(input) }
    }
}

/// Seals many at-rest strings for one vault read, where `maybe_encrypt_text` pays it per string.
/// Sync, so the caller's at-rest ticket covers every seal and the write that follows.
pub fn seal_batch<R>(f: impl FnOnce(&mut AtRestSealer) -> R) -> R {
    gate::require_held("seal_batch");
    f(&mut AtRestSealer { cipher: None })
}

/// The per-string half of [`seal_batch`].
pub struct AtRestSealer {
    /// `Some(None)`: a plaintext store; `Some(Some(cipher))`: sealed; `None`: not yet resolved.
    cipher: Option<Option<ChaCha20Poly1305>>,
}

impl AtRestSealer {
    /// `maybe_encrypt_text` for one string, sharing the batch's cipher.
    pub fn seal(&mut self, plaintext: &str) -> Result<String, String> {
        if self.cipher.is_none() {
            gate::with_sealing_key(|key| self.cipher = Some(key.map(ChaCha20Poly1305::new)))?;
        }
        let Some(Some(cipher)) = self.cipher.as_ref() else {
            return Ok(plaintext.to_string());
        };
        let framed = seal_framed_with(cipher, plaintext.as_bytes()).map_err(|e| format!("Encryption failed: {e}"))?;
        Ok(crate::simd::hex::bytes_to_hex_string(&framed))
    }

    /// `maybe_encrypt_blob` for one value, sharing the batch's cipher.
    pub fn seal_blob(&mut self, plaintext: &[u8]) -> Result<Vec<u8>, String> {
        if self.cipher.is_none() {
            gate::with_sealing_key(|key| self.cipher = Some(key.map(ChaCha20Poly1305::new)))?;
        }
        let Some(Some(cipher)) = self.cipher.as_ref() else {
            return Ok(plaintext.to_vec());
        };
        seal_framed_with(cipher, plaintext).map_err(|e| format!("blob encryption failed: {e}"))
    }

    /// [`Self::seal`], leaving an empty string empty so `<> ''` checks keep meaning "unset".
    pub fn seal_set(&mut self, plaintext: &str) -> Result<String, String> {
        if plaintext.is_empty() { Ok(String::new()) } else { self.seal(plaintext) }
    }
}

// ============================================================================
// Synchronous at-rest helpers (Concord tables, sync DB code)
// ============================================================================
//
// `maybe_encrypt`/`maybe_decrypt` are async (they may derive a key from a
// password). The Concord DB layer is synchronous and only ever uses the live
// ENCRYPTION_KEY vault, so these sync variants wrap the field-level primitives
// against the vault + the enabled flag. Discriminators for the half-migrated
// case: a key BLOB is 32 bytes raw vs 12+len+16 encrypted; a text field uses
// `looks_encrypted` (>=56 lowercase-hex chars).

/// ChaCha20-Poly1305 encrypt raw bytes with an explicit key → `nonce(12) || ct || tag(16)`.
pub fn encrypt_blob_with_key(plaintext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    seal_framed(plaintext, key).map_err(|e| format!("blob encryption failed: {}", e))
}

/// ChaCha20-Poly1305 decrypt `nonce(12) || ct || tag(16)` with an explicit key.
pub fn decrypt_blob_with_key(stored: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, String> {
    if stored.len() < NONCE_LEN + TAG_LEN {
        return Err("blob too short to be ciphertext".to_string());
    }
    open_framed(stored.to_vec(), key).ok_or_else(|| "blob decryption failed (wrong key or corrupted)".to_string())
}

/// Encrypt a secret key BLOB for at-rest storage. Off → unchanged. Enabled but
/// the vault is empty → Err (never silently persists a secret in plaintext).
pub fn maybe_encrypt_blob(plaintext: &[u8]) -> Result<Vec<u8>, String> {
    gate::require_held("maybe_encrypt_blob");
    gate::with_sealing_key(|key| match key {
        Some(key) => encrypt_blob_with_key(plaintext, key),
        None => Ok(plaintext.to_vec()),
    })?
}

/// Decrypt a secret key BLOB. Tolerant of the half-migrated DB: a 32-byte value
/// is a raw (not-yet-wrapped / encryption-off) key, and anything that fails to
/// authenticate is returned as-is, so a mixed store always reads back correctly.
pub fn maybe_decrypt_blob(stored: &[u8]) -> Vec<u8> {
    // 32 bytes = a raw key (encryption off, or a row written before the at-rest pass).
    if stored.len() == 32 {
        return stored.to_vec();
    }
    let opened = crate::state::ENCRYPTION_KEY.with_key(|key| decrypt_blob_with_key(stored, key).ok()).flatten();
    opened.or_else(|| open_blob_previous(stored)).unwrap_or_else(|| stored.to_vec())
}

/// Encrypt a text field for at-rest storage. Off → unchanged. Enabled but the
/// vault is empty → Err.
pub fn maybe_encrypt_text(plaintext: &str) -> Result<String, String> {
    gate::require_held("maybe_encrypt_text");
    gate::with_sealing_key(|key| match key {
        Some(key) => encrypt_with_key(plaintext, key),
        None => Ok(plaintext.to_string()),
    })?
}

/// Decrypt a text field. A value that doesn't look encrypted (or can't be
/// decrypted) is returned as-is — pre-migration rows and encryption-off rows.
pub fn maybe_decrypt_text(stored: &str) -> String {
    if !looks_encrypted(stored) {
        return stored.to_string();
    }
    open_with_vault(stored).unwrap_or_else(|| stored.to_string())
}

#[cfg(test)]
mod at_rest_batch_tests {
    use super::*;

    /// The vault and the enabled flag are process globals; the db-test guard serializes them.
    fn with_vault<R>(key: Option<[u8; 32]>, enabled: bool, f: impl FnOnce() -> R) -> R {
        let _guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        match key {
            Some(k) => crate::state::ENCRYPTION_KEY.set(k, &[]),
            None => crate::state::ENCRYPTION_KEY.clear(&[]),
        }
        crate::state::set_encryption_enabled(enabled);
        let out = f();
        crate::state::set_encryption_enabled(false);
        crate::state::ENCRYPTION_KEY.clear(&[]);
        out
    }

    fn rows(key: &[u8; 32]) -> Vec<String> {
        vec![
            encrypt_with_key("first", key).unwrap(),
            "plain row".to_string(),
            encrypt_with_key("", key).unwrap(),
            encrypt_with_key(&"long ".repeat(300), key).unwrap(),
            encrypt_with_key("wrong key", &[9u8; 32]).unwrap(),
            "cafe".repeat(20),
        ]
    }

    #[test]
    fn a_batch_answers_every_row_as_maybe_decrypt_does() {
        use futures_util::FutureExt;
        let key = [0x55u8; 32];
        let rows = rows(&key);
        for enabled in [true, false] {
            with_vault(Some(key), enabled, || {
                // maybe_decrypt never suspends, so it completes on the first poll.
                let expected: Vec<_> = rows.iter().map(|r| maybe_decrypt(r.clone()).now_or_never().unwrap()).collect();
                let batched = open_batch(|at_rest| rows.iter().map(|r| at_rest.open(r.clone())).collect::<Vec<_>>());
                assert_eq!(batched, expected, "encryption enabled: {enabled}");
            });
        }
    }

    #[test]
    fn a_batch_answers_every_blob_as_maybe_decrypt_blob_does() {
        let key = [0x55u8; 32];
        let blobs = vec![
            encrypt_blob_with_key(&[1u8; 32], &key).unwrap(),
            vec![2u8; 32],
            encrypt_blob_with_key(&[3u8; 32], &[9u8; 32]).unwrap(),
            vec![4u8; 10],
            encrypt_blob_with_key(b"", &key).unwrap(),
        ];
        for vault in [Some(key), None] {
            with_vault(vault, true, || {
                let expected: Vec<_> = blobs.iter().map(|b| maybe_decrypt_blob(b)).collect();
                let batched = open_batch(|at_rest| blobs.iter().map(|b| at_rest.open_blob_or_keep(b)).collect::<Vec<_>>());
                assert_eq!(batched, expected, "vault holds the key: {}", vault.is_some());
            });
        }
    }

    #[test]
    fn a_batch_opens_rows_still_under_the_key_a_pin_change_replaced() {
        let (old, new) = ([0x31u8; 32], [0x32u8; 32]);
        let text = encrypt_with_key("sealed before the change", &old).unwrap();
        let blob = encrypt_blob_with_key(&[7u8; 32], &old).unwrap();
        let (batched, single) = with_vault(Some(new), true, || {
            hold_previous_key(&old);
            let batched = open_batch(|at_rest| {
                (at_rest.open_or_keep(text.clone()), at_rest.open_blob_or_keep(&blob), at_rest.open(text.clone()))
            });
            let single = (maybe_decrypt_text(&text), maybe_decrypt_blob(&blob));
            crate::state::PREVIOUS_AT_REST_KEY.clear(&[]);
            (batched, single)
        });
        assert_eq!(batched.0, "sealed before the change");
        assert_eq!(batched.1, vec![7u8; 32]);
        assert_eq!(batched.2, Ok("sealed before the change".to_string()));
        assert_eq!((batched.0, batched.1), single, "the batch answers as the single-row opens do");
    }

    #[test]
    fn plaintext_rows_never_need_the_key() {
        let got = with_vault(None, true, || open_batch(|at_rest| vec![at_rest.open("hello".into()), at_rest.open("a b c".into())]));
        assert_eq!(got, vec![Ok("hello".to_string()), Ok("a b c".to_string())]);
    }

    #[test]
    fn a_ciphertext_with_no_key_in_the_vault_is_refused_while_encryption_is_on() {
        let sealed = encrypt_with_key("secret", &[0x55u8; 32]).unwrap();
        let on = with_vault(None, true, || open_batch(|at_rest| at_rest.open(sealed.clone())));
        assert_eq!(on, Err(()));
        let off = with_vault(None, false, || open_batch(|at_rest| at_rest.open(sealed.clone())));
        assert_eq!(off, Ok(sealed), "encryption off: an undecryptable row reads through as-is");
    }
}

#[cfg(test)]
mod attachment_cipher_tests {
    use super::*;

    /// Ciphertexts sealed by aes-gcm 0.10.3: files already on Blossom servers must keep opening.
    const PINNED: [(usize, &str); 6] = [
        (0, "022f841c702b66b0bec8111f67de221d"),
        (1, "292017643f9281af327f9487e3df3e3d7c"),
        (15, "29a932a407ebe042f8dc56e1ba4ae84d9c12aa8198954368a48d9deebb7ab9"),
        (16, "29a932a407ebe042f8dc56e1ba4ae8fc890ce0e3fa7321a07ba4f5bedc8e26e7"),
        (17, "29a932a407ebe042f8dc56e1ba4ae8fcf1bed63597cf6053bc96b53c32185e0ecd"),
        (100, "29a932a407ebe042f8dc56e1ba4ae8fcf13fc2f1f1a2cc0856a0d376defbf35bef7b179b6ad5b2a9f52b19922f7cf2bc4960c60abb73d0a56dabe7c406cb1555ca5427dad72a529c7f8f0c592ce2d0c49b46f9f9011bda808e760db92ad6ecc171a88a1ce072e4f68ec1b5cc3a5e23c37c645be7"),
    ];

    #[test]
    fn attachment_cipher_matches_pinned_vectors() {
        let params = EncryptionParams {
            key: "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f".to_string(),
            nonce: "a0a1a2a3a4a5a6a7a8a9aaabacadaeaf".to_string(),
        };
        for (len, want) in PINNED {
            let pt: Vec<u8> = (0..len).map(|i| (i * 7 + 3) as u8).collect();
            let sealed = encrypt_data(&pt, &params).unwrap();
            assert_eq!(hex::encode(&sealed), want, "seal len={len}");
            let ct = hex::decode(want).unwrap();
            assert_eq!(decrypt_data(&ct, &params.key, &params.nonce).unwrap(), pt, "open len={len}");
            let mut bad = ct.clone();
            *bad.last_mut().unwrap() ^= 1;
            let (_, served) = open_attachment(bad.clone(), &params.key, &params.nonce).unwrap_err();
            assert_eq!(served, bad, "a refused blob comes back as served, len={len}");
        }
    }
}

#[cfg(test)]
mod at_rest_tests {
    use super::*;

    #[test]
    fn blob_roundtrip_with_explicit_key() {
        let key = [7u8; 32];
        let secret = [0x42u8; 32];
        let ct = encrypt_blob_with_key(&secret, &key).unwrap();
        assert_eq!(ct.len(), 12 + 32 + 16, "nonce + ciphertext + tag");
        assert_ne!(&ct[12..44], &secret[..], "ciphertext must not equal plaintext");
        assert_eq!(decrypt_blob_with_key(&ct, &key).unwrap(), secret.to_vec());
    }

    #[test]
    fn blob_wrong_key_fails() {
        let ct = encrypt_blob_with_key(&[1u8; 32], &[7u8; 32]).unwrap();
        assert!(decrypt_blob_with_key(&ct, &[9u8; 32]).is_err());
    }

    #[test]
    fn encrypted_text_is_always_detected_as_encrypted() {
        // Even the shortest fields ("[]", "{}", "") must exceed the looks_encrypted floor
        // so they round-trip through maybe_decrypt_text.
        let key = [3u8; 32];
        for s in ["", "[]", "{}", "a"] {
            let ct = encrypt_with_key(s, &key).unwrap();
            assert!(looks_encrypted(&ct), "ciphertext for {:?} must look encrypted", s);
            assert_eq!(decrypt_with_key(&ct, &key).unwrap(), s);
        }
    }
}

// ============================================================================
// Image Metadata — thumbhash + dimensions for file attachments
// ============================================================================

/// Re-export SIMD nearest-neighbor downsample from simd::image.
pub use crate::simd::image::nearest_neighbor_downsample_rgba;

/// Generate a thumbhash from RGBA8 pixel data.
///
/// Downscales to fit within 100x100 (ThumbHash's max) using fast nearest-neighbor,
/// then hashes. Returns the base91-encoded thumbhash string.
pub fn generate_thumbhash_from_rgba(pixels: &[u8], width: u32, height: u32) -> Option<String> {
    use fast_thumbhash::{rgba_to_thumb_hash, base91_encode};

    const MAX_DIM: u32 = 100;

    let (thumb_w, thumb_h) = if width <= MAX_DIM && height <= MAX_DIM {
        (width, height)
    } else if width > height {
        (MAX_DIM, (MAX_DIM * height / width).max(1))
    } else {
        ((MAX_DIM * width / height).max(1), MAX_DIM)
    };

    let thumbnail = if thumb_w == width && thumb_h == height {
        pixels.to_vec()
    } else {
        nearest_neighbor_downsample_rgba(pixels, width, height, thumb_w, thumb_h)
    };

    let hash = rgba_to_thumb_hash(thumb_w as usize, thumb_h as usize, &thumbnail);
    Some(base91_encode(&hash))
}

/// Decode an image with allocation limits. A tiny file declaring 60000×60000
/// would otherwise allocate ~14 GB before a single pixel decodes — every
/// decode of bytes we didn't author must go through this.
///
/// Applies EXIF orientation to the pixels. Camera photos store their pixels in
/// the sensor's native axis plus an orientation tag; `<img>` honours that tag,
/// but our re-encode strips all metadata, so an un-baked decode would ship the
/// sensor pixels with no tag and the receiver sees the photo rotated. Baking it
/// in here keeps every downstream path (compress, thumbhash, dimensions) upright.
pub fn decode_image_bounded(bytes: &[u8]) -> Result<image::DynamicImage, String> {
    use image::ImageDecoder;
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("image format: {e}"))?;
    reader.limits(bounded_image_limits());
    let mut decoder = reader.into_decoder().map_err(|e| format!("image decode: {e}"))?;
    // Read the tag before consuming the decoder; formats without one report NoTransforms.
    let orientation = decoder.orientation().map_err(|e| format!("image orientation: {e}"))?;
    let mut img = image::DynamicImage::from_decoder(decoder)
        .map_err(|e| format!("image decode: {e}"))?;
    img.apply_orientation(orientation);
    Ok(img)
}

/// Shared decode limits for [`decode_image_bounded`] and call sites that need
/// their own `ImageReader` (fixed-format decodes).
pub fn bounded_image_limits() -> image::Limits {
    let mut limits = image::Limits::default();
    limits.max_image_width = Some(16_384);
    limits.max_image_height = Some(16_384);
    limits.max_alloc = Some(256 * 1024 * 1024);
    limits
}

/// Generate image metadata (thumbhash + dimensions) from raw file bytes.
///
/// Returns None if the bytes can't be decoded as an image.
/// Used by `send_file_dm` to automatically include preview metadata for images.
pub fn generate_image_metadata(file_bytes: &[u8]) -> Option<crate::types::ImageMetadata> {
    let img = decode_image_bounded(file_bytes).ok()?;
    let width = img.width();
    let height = img.height();

    // Shrink before converting: a full-resolution RGBA copy of a phone photo is
    // ~50 MB, for a hash that reads 100 pixels a side.
    let small = if width > 100 || height > 100 { img.thumbnail(100, 100) } else { img };
    let rgba = small.to_rgba8();
    let thumbhash = generate_thumbhash_from_rgba(rgba.as_raw(), rgba.width(), rgba.height())?;

    Some(crate::types::ImageMetadata {
        thumbhash,
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_senders_mime_can_only_name_a_plain_extension() {
        use super::extension_from_mime;
        assert_eq!(extension_from_mime("image/png"), "png");
        assert_eq!(extension_from_mime("application/x-bittorrent"), "bin");
        assert_eq!(extension_from_mime("audio/opus"), "opus");
        assert_eq!(extension_from_mime("x/.\\..\\..\\AppData\\Startup\\a.bat"), "bin");
        assert_eq!(extension_from_mime("x/../../etc"), "bin");
        assert_eq!(extension_from_mime("nothing"), "bin");
    }

    use super::*;

    /// A consumer that judges media by its BYTES needs the bytes to be
    /// readable. Video returning octet-stream meant every video was downloaded,
    /// decrypted and then discarded as an unknown type.
    #[test]
    fn magic_bytes_name_video_and_bitmaps() {
        let mut mp4 = vec![0u8, 0, 0, 0x20];
        mp4.extend_from_slice(b"ftypisom");
        assert_eq!(mime_from_magic_bytes(&mp4), "video/mp4");

        let mut mov = vec![0u8, 0, 0, 0x14];
        mov.extend_from_slice(b"ftypqt  ");
        assert_eq!(mime_from_magic_bytes(&mov), "video/quicktime");

        for (brand, mime) in [(b"3gp4", "video/3gpp"), (b"3gp6", "video/3gpp"), (b"3g2a", "video/3gpp2")] {
            let mut v = vec![0u8, 0, 0, 0x14];
            v.extend_from_slice(b"ftyp");
            v.extend_from_slice(brand);
            assert_eq!(mime_from_magic_bytes(&v), mime);
        }

        let ftyp = |major: &[u8; 4], compat: &[u8]| {
            let mut b = ((16 + compat.len()) as u32).to_be_bytes().to_vec();
            b.extend_from_slice(b"ftyp");
            b.extend_from_slice(major);
            b.extend_from_slice(&[0; 4]);
            b.extend_from_slice(compat);
            b.extend_from_slice(&[0, 0, 0, 8, b'm', b'e', b't', b'a']);
            b
        };
        assert_eq!(mime_from_magic_bytes(&ftyp(b"avif", b"mif1miaf")), "image/avif");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"mif1", b"miafavifMA1B")), "image/avif");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"avis", b"msf1")), "image/avif");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"heic", b"mif1heic")), "image/heic");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"mif1", b"heic")), "image/heic");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"msf1", b"hevc")), "image/heic-sequence");
        assert_eq!(mime_from_magic_bytes(&ftyp(b"isom", b"iso2avc1mp41")), "video/mp4");
        for m in ["image/avif", "image/heic", "image/heif", "image/heic-sequence"] {
            assert!(RECOGNISED_MIMES.contains(&m), "{m}");
            assert_eq!(mime_from_extension(&extension_from_mime(m)), m);
        }

        let mut webm = vec![0x1A, 0x45, 0xDF, 0xA3];
        webm.extend_from_slice(&[0u8; 20]);
        webm.extend_from_slice(b"webm");
        webm.extend_from_slice(&[0u8; 40]);
        assert_eq!(mime_from_magic_bytes(&webm), "video/webm");

        let mut mkv = vec![0x1A, 0x45, 0xDF, 0xA3];
        mkv.extend_from_slice(&[0u8; 64]);
        assert_eq!(mime_from_magic_bytes(&mkv), "video/x-matroska");

        let mut bmp = b"BM".to_vec();
        bmp.extend_from_slice(&[0u8; 20]);
        assert_eq!(mime_from_magic_bytes(&bmp), "image/bmp");
    }

    /// The list and the function must not drift: every entry has to be
    /// reachable, or a consumer trusts a type it will never be handed.
    #[test]
    fn every_recognised_mime_is_reachable_from_some_bytes() {
        let mut webm = vec![0x1A, 0x45, 0xDF, 0xA3];
        webm.extend_from_slice(&[0u8; 20]);
        webm.extend_from_slice(b"webm");
        webm.resize(80, 0);
        let mut mkv = vec![0x1A, 0x45, 0xDF, 0xA3];
        mkv.resize(80, 0);
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[0u8; 4]);
        webp.extend_from_slice(b"WEBP____");

        let samples: Vec<Vec<u8>> = vec![
            vec![0x89, b'P', b'N', b'G'],
            vec![0xFF, 0xD8, 0xFF, 0xE0],
            b"GIF89a__".to_vec(),
            webp,
            vec![0x49, 0x49, 0x2A, 0x00],
            vec![0x00, 0x00, 0x01, 0x00],
            b"<svg xmlns".to_vec(),
            b"BM______".to_vec(),
            webm,
            mkv,
            b"\0\0\0\x14ftypqt  ".to_vec(),
            b"\0\0\0\x20ftypisom".to_vec(),
            b"\0\0\0\x14ftyp3gp4".to_vec(),
            b"\0\0\0\x14ftyp3g2a".to_vec(),
            vec![0xFF, 0x0A, 0x00, 0x00],
            b"\0\0\0\x10ftypavif\0\0\0\0".to_vec(),
            b"\0\0\0\x10ftypheic\0\0\0\0".to_vec(),
            b"\0\0\0\x10ftypmif1\0\0\0\0".to_vec(),
            b"\0\0\0\x10ftyphevc\0\0\0\0".to_vec(),
            b"\0\0\0\x10ftypmsf1\0\0\0\0".to_vec(),
        ];
        let reachable: std::collections::HashSet<&str> =
            samples.iter().map(|b| mime_from_magic_bytes(b)).collect();
        for m in RECOGNISED_MIMES {
            assert!(reachable.contains(m), "{m} is listed but no bytes produce it");
        }
        assert_eq!(reachable.len(), RECOGNISED_MIMES.len(), "and nothing is produced that is not listed");
    }

    /// The still-image answers must not have moved.
    #[test]
    fn magic_bytes_still_name_the_image_types() {
        assert_eq!(mime_from_magic_bytes(&[0x89, b'P', b'N', b'G']), "image/png");
        assert_eq!(mime_from_magic_bytes(&[0xFF, 0xD8, 0xFF, 0xE0]), "image/jpeg");
        assert_eq!(mime_from_magic_bytes(b"GIF89a__"), "image/gif");
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&[0u8; 4]);
        webp.extend_from_slice(b"WEBP____");
        assert_eq!(mime_from_magic_bytes(&webp), "image/webp");
        assert_eq!(mime_from_magic_bytes(b"<svg xmlns"), "image/svg+xml");
        assert_eq!(mime_from_magic_bytes(&[0xDE, 0xAD, 0xBE, 0xEF]), "application/octet-stream");
        assert_eq!(mime_from_magic_bytes(&[]), "application/octet-stream", "a short read is not a type");
        assert_eq!(mime_from_magic_bytes(b"Bm"), "application/octet-stream", "and BMP is case-sensitive");
    }

    // ========================================================================
    // encrypt_with_key / decrypt_with_key roundtrip tests
    // ========================================================================

    fn test_key() -> [u8; 32] {
        [0x42u8; 32]
    }

    fn alt_key() -> [u8; 32] {
        [0x99u8; 32]
    }

    #[test]
    fn encrypt_decrypt_roundtrip_simple() {
        let key = test_key();
        let plaintext = "hello world";
        let encrypted = encrypt_with_key(plaintext, &key).expect("encryption should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decryption should succeed");
        assert_eq!(decrypted, plaintext, "roundtrip should preserve plaintext");
    }

    #[test]
    fn encrypt_decrypt_100_random_strings() {
        use rand::Rng;
        let key = test_key();
        let mut rng = rand::thread_rng();
        for i in 0..100 {
            let len = rng.gen_range(1..=200);
            let s: String = (0..len).map(|_| rng.gen_range(0x20u8..0x7f) as char).collect();
            let enc = encrypt_with_key(&s, &key)
                .unwrap_or_else(|e| panic!("encryption failed on iteration {}: {}", i, e));
            let dec = decrypt_with_key(&enc, &key)
                .unwrap_or_else(|e| panic!("decryption failed on iteration {}: {}", i, e));
            assert_eq!(dec, s, "roundtrip failed on iteration {}", i);
        }
    }

    #[test]
    fn encrypt_decrypt_empty_string() {
        let key = test_key();
        let encrypted = encrypt_with_key("", &key).expect("encrypting empty string should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decrypting empty string should succeed");
        assert_eq!(decrypted, "", "empty string roundtrip should produce empty string");
    }

    #[test]
    fn encrypt_decrypt_large_string() {
        let key = test_key();
        let plaintext = "A".repeat(10 * 1024); // 10 KB
        let encrypted = encrypt_with_key(&plaintext, &key).expect("encrypting 10KB should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decrypting 10KB should succeed");
        assert_eq!(decrypted, plaintext, "10KB roundtrip should preserve content");
    }

    #[test]
    fn decrypt_with_wrong_key_fails() {
        let key = test_key();
        let wrong_key = alt_key();
        let encrypted = encrypt_with_key("secret data", &key).expect("encryption should succeed");
        let result = decrypt_with_key(&encrypted, &wrong_key);
        assert!(result.is_err(), "decryption with wrong key should fail");
    }

    #[test]
    fn decrypt_corrupted_ciphertext_fails() {
        let key = test_key();
        let mut encrypted = encrypt_with_key("secret data", &key).expect("encryption should succeed");
        // Corrupt a byte in the ciphertext portion (past the 24-char nonce)
        let bytes: Vec<u8> = encrypted.bytes().collect();
        if bytes.len() > 30 {
            let mut chars: Vec<char> = encrypted.chars().collect();
            // Flip a hex digit in the ciphertext area
            chars[30] = if chars[30] == '0' { 'f' } else { '0' };
            encrypted = chars.into_iter().collect();
        }
        let result = decrypt_with_key(&encrypted, &key);
        assert!(result.is_err(), "decryption of corrupted ciphertext should fail");
    }

    #[test]
    fn different_keys_produce_different_ciphertext() {
        let key1 = test_key();
        let key2 = alt_key();
        let plaintext = "same plaintext";
        let enc1 = encrypt_with_key(plaintext, &key1).expect("enc1 should succeed");
        let enc2 = encrypt_with_key(plaintext, &key2).expect("enc2 should succeed");
        // Ciphertexts after the nonce portion should differ (nonces differ too since random)
        assert_ne!(enc1, enc2, "different keys should produce different ciphertext");
    }

    #[test]
    fn nonce_is_always_different() {
        let key = test_key();
        let plaintext = "same string encrypted twice";
        let enc1 = encrypt_with_key(plaintext, &key).expect("enc1 should succeed");
        let enc2 = encrypt_with_key(plaintext, &key).expect("enc2 should succeed");
        // The first 24 hex chars are the nonce
        let nonce1 = &enc1[..24];
        let nonce2 = &enc2[..24];
        assert_ne!(nonce1, nonce2, "nonces should differ between encryptions of the same plaintext");
    }

    #[test]
    fn unicode_content_preserved() {
        let key = test_key();
        let plaintext = "Hello \u{1F600} \u{1F4A9} \u{1F30D} \u{00E9}\u{00E0}\u{00FC} \u{4E16}\u{754C} \u{0410}\u{0411}\u{0412}";
        let encrypted = encrypt_with_key(plaintext, &key).expect("encrypting unicode should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decrypting unicode should succeed");
        assert_eq!(decrypted, plaintext, "unicode content should be preserved through encrypt/decrypt");
    }

    #[test]
    fn decrypt_too_short_ciphertext_fails() {
        let key = test_key();
        let result = decrypt_with_key("abcdef", &key);
        assert!(result.is_err(), "ciphertext shorter than 24 hex chars should fail");
        assert!(result.unwrap_err().contains("too short"), "error should mention too short");
    }

    #[test]
    fn encrypt_output_is_hex_encoded() {
        let key = test_key();
        let encrypted = encrypt_with_key("test", &key).expect("encryption should succeed");
        assert!(encrypted.chars().all(|c| c.is_ascii_hexdigit()),
            "encrypted output should be entirely hex characters");
    }

    #[test]
    fn encrypt_output_has_correct_structure() {
        let key = test_key();
        let encrypted = encrypt_with_key("test", &key).expect("encryption should succeed");
        // Must be at least 24 hex chars (nonce) + some ciphertext
        assert!(encrypted.len() > 24,
            "encrypted output should have nonce (24 hex chars) plus ciphertext");
        // Length should be even (hex pairs)
        assert_eq!(encrypted.len() % 2, 0,
            "encrypted output length should be even (hex pairs)");
    }

    #[test]
    fn encrypt_decrypt_special_characters() {
        let key = test_key();
        let plaintext = r#"!@#$%^&*()_+-=[]{}|;':",.<>?/\`~"#;
        let encrypted = encrypt_with_key(plaintext, &key).expect("encrypting special chars should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decrypting special chars should succeed");
        assert_eq!(decrypted, plaintext, "special characters should survive roundtrip");
    }

    #[test]
    fn encrypt_decrypt_newlines_and_whitespace() {
        let key = test_key();
        let plaintext = "line1\nline2\r\nline3\ttab\0null";
        let encrypted = encrypt_with_key(plaintext, &key).expect("encrypting whitespace should succeed");
        let decrypted = decrypt_with_key(&encrypted, &key).expect("decrypting whitespace should succeed");
        assert_eq!(decrypted, plaintext, "whitespace and control chars should survive roundtrip");
    }

    #[test]
    fn decrypt_invalid_hex_in_nonce_fails() {
        let key = test_key();
        // 24 chars of invalid hex + some ciphertext
        let bad = "zzzzzzzzzzzzzzzzzzzzzzzz0000000000000000";
        let result = decrypt_with_key(bad, &key);
        assert!(result.is_err(), "invalid hex in nonce should fail");
    }

    #[test]
    fn decrypt_invalid_hex_in_ciphertext_fails() {
        let key = test_key();
        // Valid nonce (24 hex chars) + invalid ciphertext hex
        let bad = "000000000000000000000000gggggggg";
        let result = decrypt_with_key(bad, &key);
        assert!(result.is_err(), "invalid hex in ciphertext should fail");
    }

    // ========================================================================
    // hex module tests
    // ========================================================================

    #[test]
    fn hex_encode_decode_roundtrip() {
        let data = vec![0x00, 0x01, 0xff, 0x80, 0x7f];
        let encoded = hex::encode(&data);
        let decoded = hex::decode(&encoded).expect("decode should succeed");
        assert_eq!(decoded, data, "hex encode/decode roundtrip should preserve bytes");
    }

    #[test]
    fn hex_decode_odd_length_error() {
        let result = hex::decode("abc");
        assert!(result.is_err(), "odd-length hex string should fail");
        assert!(result.unwrap_err().contains("Odd-length"), "error should mention odd-length");
    }

    #[test]
    fn hex_decode_invalid_hex_error() {
        let result = hex::decode("zzzz");
        assert!(result.is_err(), "invalid hex characters should fail");
    }

    #[test]
    fn hex_encode_empty() {
        assert_eq!(hex::encode(&[]), "", "encoding empty bytes should produce empty string");
    }

    #[test]
    fn hex_decode_empty() {
        let decoded = hex::decode("").expect("decoding empty string should succeed");
        assert!(decoded.is_empty(), "decoding empty string should produce empty vec");
    }

    // ========================================================================
    // Key derivation
    // ========================================================================

    /// Every account before per-account salts derives exactly this; if it ever changed, no
    /// existing PIN would unlock. The value comes from the argon2 crate run on its own.
    #[tokio::test]
    async fn the_legacy_derivation_is_unchanged() {
        let key = derive_key("legacy-check", &Kdf::Legacy).await;
        assert_eq!(
            crate::simd::hex::bytes_to_hex_string(&key),
            "3be43f3aae893d0a07de2d1820ebdb9908ce98e07f50dab5cbfaded6fd8a5dcf"
        );
    }

    #[tokio::test]
    async fn a_salt_makes_the_same_pin_a_different_key() {
        let (a, b) = (Kdf::fresh(), Kdf::fresh());
        assert_ne!(a, b, "every credential gets its own salt");
        let ka = derive_key("123456", &a).await;
        assert_eq!(ka, derive_key("123456", &a).await, "deterministic for one salt");
        assert_ne!(ka, derive_key("123456", &b).await);
        assert_ne!(ka, derive_key("123456", &Kdf::Legacy).await);
    }

    #[test]
    fn the_stored_derivation_round_trips_and_refuses_what_it_does_not_know() {
        let kdf = Kdf::fresh();
        let stored = kdf.descriptor().unwrap();
        assert!(stored.starts_with("argon2id-v2:"));
        assert_eq!(Kdf::parse(&stored).unwrap(), kdf);
        assert_eq!(Kdf::Legacy.descriptor(), None, "legacy is stored as no row");
        for bad in ["argon2id-v3:00", "argon2id-v2:abcd", "argon2id-v2:zz", "", "legacy"] {
            assert!(Kdf::parse(bad).is_err(), "{bad:?} must not parse");
        }
    }

    #[test]
    fn generate_thumbhash_from_bytes_basic() {
        // 2x2 red pixel image in RGBA
        let pixels: Vec<u8> = vec![
            255, 0, 0, 255,  255, 0, 0, 255,
            255, 0, 0, 255,  255, 0, 0, 255,
        ];
        let result = super::generate_thumbhash_from_rgba(&pixels, 2, 2);
        assert!(result.is_some());
        assert!(!result.unwrap().is_empty());
    }

    #[test]
    fn generate_image_metadata_from_bytes() {
        // Create a 4x4 blue PNG in memory
        let img = image::RgbaImage::from_pixel(4, 4, image::Rgba([0, 0, 255, 255]));
        let mut buf = Vec::new();
        let mut cursor = std::io::Cursor::new(&mut buf);
        img.write_to(&mut cursor, image::ImageFormat::Png).unwrap();

        let meta = super::generate_image_metadata(&buf);
        assert!(meta.is_some());
        let meta = meta.unwrap();
        assert_eq!(meta.width, 4);
        assert_eq!(meta.height, 4);
        assert!(!meta.thumbhash.is_empty());
    }

    #[test]
    fn generate_image_metadata_non_image() {
        let text_bytes = b"this is not an image";
        let meta = super::generate_image_metadata(text_bytes);
        assert!(meta.is_none());
    }
}
