//! The app exe inside the setup file: compressed, with its minisign signature, appended to the
//! unpacker's own file. Nothing runs or is written until the signature checks out against the
//! release key, the same one the in-app updater trusts.
//!
//! Layout: `[packed exe][signature text][manifest json][manifest len u32 LE][MAGIC]`. The exe is
//! xz (LZMA2 9e, one dictionary over the whole file, x86 BCJ on x64): the smallest of those
//! measured, unpacked in about 3 s.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

pub const MAGIC: &[u8; 8] = b"VINSTPL2";

/// The release signing key (`plugins.updater.pubkey` in the Tauri config), base64 of the minisign text.
pub const RELEASE_KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IDQwRUU4N0Y0RTFEN0VCRTQKUldUazY5Zmg5SWZ1UUk0bEhjRlc2cWZsRWJpb3BSNXVjaFBKYzdmZzF4VENuREkrbEV4aFoxTXgK";

/// The key this build trusts: the release key, unless a test build was given its own
/// (`VECTOR_SETUP_PUBKEY` at compile time, from a key made for that one CI run).
pub fn trusted_key() -> &'static str {
    option_env!("VECTOR_SETUP_PUBKEY").unwrap_or(RELEASE_KEY)
}

/// A test build: it trusts a key other than the release one.
pub fn is_test_build() -> bool {
    trusted_key() != RELEASE_KEY
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Manifest {
    pub version: String,
    pub arch: String,
    pub exe_len: u64,
    pub packed_len: u64,
    pub sig_len: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Error {
    NoPayload,
    Corrupt,
    BadKey,
    BadSignature,
    Unpack,
}

pub struct Payload<'a> {
    pub manifest: Manifest,
    /// Where the payload begins: everything before it is the installer's own code.
    pub start: usize,
    packed: &'a [u8],
    signature: &'a [u8],
}

/// Seals `exe` for appending to an installer: `signature` is the minisign `.sig` text for `exe`.
#[cfg(feature = "pack")]
pub fn seal(exe: &[u8], signature: &str, version: &str, arch: &str) -> Vec<u8> {
    use std::io::Write;
    let mut lzma = xz2::stream::LzmaOptions::new_preset(9 | 0x8000_0000).expect("xz preset 9e");
    // A dictionary as large as the exe: every repeat in it can be found, whatever its distance.
    let dict = (exe.len() as u64).next_multiple_of(1 << 20).clamp(8 << 20, 1 << 30) as u32;
    lzma.dict_size(dict);
    let mut filters = xz2::stream::Filters::new();
    if arch == "x64" {
        filters.x86();
    }
    filters.lzma2(&lzma);
    let stream = xz2::stream::Stream::new_stream_encoder(&filters, xz2::stream::Check::None).expect("xz encoder");
    let mut encoder = xz2::write::XzEncoder::new_stream(Vec::new(), stream);
    encoder.write_all(exe).expect("xz compress");
    let packed = encoder.finish().expect("xz compress");
    let manifest = Manifest { version: version.into(), arch: arch.into(), exe_len: exe.len() as u64, packed_len: packed.len() as u64, sig_len: signature.len() as u64 };
    let json = serde_json::to_vec(&manifest).expect("manifest json");
    let mut out = packed;
    out.extend_from_slice(signature.as_bytes());
    out.extend_from_slice(&json);
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(MAGIC);
    out
}

/// Finds the payload at the end of the installer's own bytes.
pub fn find(file: &[u8]) -> Result<Payload<'_>, Error> {
    let n = file.len();
    if n < MAGIC.len() + 4 || &file[n - MAGIC.len()..] != MAGIC {
        return Err(Error::NoPayload);
    }
    let len_at = n - MAGIC.len() - 4;
    let jlen = u32::from_le_bytes(file[len_at..len_at + 4].try_into().unwrap()) as usize;
    let json = file.get(len_at.checked_sub(jlen).ok_or(Error::Corrupt)?..len_at).ok_or(Error::Corrupt)?;
    let manifest: Manifest = serde_json::from_slice(json).map_err(|_| Error::Corrupt)?;
    let sig_end = len_at - jlen;
    let sig_start = sig_end.checked_sub(manifest.sig_len as usize).ok_or(Error::Corrupt)?;
    let packed_start = sig_start.checked_sub(manifest.packed_len as usize).ok_or(Error::Corrupt)?;
    Ok(Payload { signature: &file[sig_start..sig_end], packed: &file[packed_start..sig_start], manifest, start: packed_start })
}

impl Payload<'_> {
    /// The exe, only if its signature holds for `key` (base64 minisign public key).
    #[cfg(feature = "pack")]
    pub fn open(&self, key: &str) -> Result<Vec<u8>, Error> {
        use std::io::Read;
        let mut exe = Vec::with_capacity(self.manifest.exe_len as usize);
        let stream = xz2::stream::Stream::new_stream_decoder(u64::MAX, 0).map_err(|_| Error::Unpack)?;
        xz2::read::XzDecoder::new_stream(self.packed, stream).read_to_end(&mut exe).map_err(|_| Error::Unpack)?;
        if exe.len() as u64 != self.manifest.exe_len {
            return Err(Error::Unpack);
        }
        verify(&exe, self.signature, key)?;
        Ok(exe)
    }

    pub fn signature(&self) -> &[u8] {
        self.signature
    }
}

/// The app a run installs: Vector itself, unpacked beside its signature by the setup file.
#[derive(Debug)]
pub struct Bundle {
    pub manifest: Manifest,
    pub signature: Vec<u8>,
    pub exe: Exe,
}

#[derive(Debug)]
pub enum Exe {
    File(PathBuf),
    Bytes(Vec<u8>),
}

/// Beside the unpacked exe: its signature and manifest, for the run in setup mode.
pub const SIG_FILE: &str = "setup.sig";
pub const MANIFEST_FILE: &str = "setup.json";

impl Bundle {
    /// The bundle the setup file unpacked next to `exe`.
    pub fn beside(exe: PathBuf) -> Option<Bundle> {
        let dir = exe.parent()?;
        let manifest = serde_json::from_slice(&std::fs::read(dir.join(MANIFEST_FILE)).ok()?).ok()?;
        let signature = std::fs::read(dir.join(SIG_FILE)).ok()?;
        Some(Bundle { manifest, signature, exe: Exe::File(exe) })
    }

    /// The exe's bytes, only if its signature holds for `key`.
    pub fn open(&self, key: &str) -> Result<Vec<u8>, Error> {
        let exe = match &self.exe {
            Exe::File(path) => std::fs::read(path).map_err(|_| Error::Unpack)?,
            Exe::Bytes(b) => b.clone(),
        };
        verify(&exe, &self.signature, key)?;
        Ok(exe)
    }
}

/// Does `signature` (minisign text, or the release's base64 of it) hold for `exe` under `key`?
pub fn verify(exe: &[u8], signature: &[u8], key: &str) -> Result<(), Error> {
    {
        use base64::Engine;
        let b64 = base64::engine::general_purpose::STANDARD;
        let key_text = String::from_utf8(b64.decode(key).map_err(|_| Error::BadKey)?).map_err(|_| Error::BadKey)?;
        let key = minisign_verify::PublicKey::decode(&key_text).map_err(|_| Error::BadKey)?;
        // The sidecar the release uploads is base64 of the .sig; accept the plain text too.
        let sig_text = std::str::from_utf8(signature).map_err(|_| Error::BadSignature)?;
        let sig_text = match b64.decode(sig_text.trim()).ok().and_then(|b| String::from_utf8(b).ok()) {
            Some(decoded) if decoded.starts_with("untrusted comment") => decoded,
            _ => sig_text.to_string(),
        };
        let sig = minisign_verify::Signature::decode(&sig_text).map_err(|_| Error::BadSignature)?;
        key.verify(exe, &sig, false).map_err(|_| Error::BadSignature)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    // The updater's own test pair (src backend/install.rs): signs b"bundle"-style bytes.
    pub(crate) const KEY: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IHRlc3QKUldRQkFnTUVCUVlIQ0FPaEI3L3p6aEMrSFhEZEdPZEx3SmxuNU5Zd202VU5YeDNjaG1RU1ZURzQK";
    pub(crate) const SIG: &str = "dW50cnVzdGVkIGNvbW1lbnQ6IHNpZ25hdHVyZSBmcm9tIHRhdXJpIHNlY3JldCBrZXkKUlVRQkFnTUVCUVlIQ0hxcStvenNSbDhVTG5LMGN0Q3ZJYnFPNXFrd3BMcGt6TmJTRW9CZE1YV0JDMnNYWlFIODVBbkg3RWlOUlFqbzNMMEVnNkZQaWNvMHRPeTFkOGxjcWdrPQp0cnVzdGVkIGNvbW1lbnQ6IHRpbWVzdGFtcDowCWZpbGU6YnVuZGxlCnZwSzJNcU9hQ1QrUFcvTUpvNjhIbkJXKzB4RHdaNXFCM0I3anl6aWpJUlhxSDZWTEtwY0ZpbEFBWFNKaWZ0aXZ4QkVrUFlYQ0pTM1c2V21maUVSR0NBPT0K";
    const SIGNED: &[u8] = b"vector update bundle";

    #[cfg(feature = "pack")]
    fn installer() -> Vec<u8> {
        let mut file = b"MZ pretend installer code".to_vec();
        file.extend(seal(SIGNED, SIG, "0.6.0", "x64"));
        file
    }

    #[test]
    #[cfg(feature = "pack")]
    fn a_signed_payload_opens_whatever_precedes_it() {
        let file = installer();
        let p = find(&file).unwrap();
        assert_eq!(p.manifest.version, "0.6.0");
        assert_eq!(p.open(KEY).unwrap(), SIGNED);
    }

    #[test]
    #[cfg(feature = "pack")]
    fn a_changed_payload_is_refused() {
        let mut file = installer();
        let other = seal(b"vector update bundlX", SIG, "0.6.0", "x64");
        file.truncate(25);
        file.extend(other);
        assert_eq!(find(&file).unwrap().open(KEY), Err(Error::BadSignature));
    }

    #[test]
    #[cfg(feature = "pack")]
    fn another_key_is_refused() {
        let file = installer();
        assert_eq!(find(&file).unwrap().open(RELEASE_KEY), Err(Error::BadSignature));
    }

    #[test]
    #[cfg(feature = "pack")]
    fn a_bare_installer_has_no_payload() {
        assert!(matches!(find(b"MZ nothing here at all"), Err(Error::NoPayload)));
    }

    #[test]
    fn the_release_key_decodes() {
        use base64::Engine;
        let text = String::from_utf8(base64::engine::general_purpose::STANDARD.decode(RELEASE_KEY).unwrap()).unwrap();
        assert!(minisign_verify::PublicKey::decode(&text).is_ok());
    }
}
