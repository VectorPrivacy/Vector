//! DPAPI: the key sealed to this Windows user's logon credential. Nothing is stored outside the
//! wrap itself, and another user, or this folder on another PC, can't open it.

use windows::Win32::Foundation::{HLOCAL, LocalFree};
use windows::Win32::Security::Cryptography::{
    CRYPT_INTEGER_BLOB, CRYPTPROTECT_UI_FORBIDDEN, CryptProtectData, CryptUnprotectData,
};
use zeroize::Zeroizing;

pub struct Dpapi;

fn blob(bytes: &[u8]) -> CRYPT_INTEGER_BLOB {
    CRYPT_INTEGER_BLOB { cbData: bytes.len() as u32, pbData: bytes.as_ptr() as *mut u8 }
}

/// The output DPAPI allocated, copied out and freed.
fn take(out: CRYPT_INTEGER_BLOB) -> Zeroizing<Vec<u8>> {
    // SAFETY: DPAPI filled `out` with a LocalAlloc'd buffer of `cbData` bytes, freed here once.
    unsafe {
        let bytes = Zeroizing::new(std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec());
        std::ptr::write_bytes(out.pbData, 0, out.cbData as usize);
        let _ = LocalFree(Some(HLOCAL(out.pbData.cast())));
        bytes
    }
}

impl vector_core::device_key::Keystore for Dpapi {
    fn name(&self) -> &'static str {
        "dpapi"
    }

    fn seal(&self, id: &str, key: &[u8; 32]) -> Result<String, String> {
        let input = blob(key);
        // The id as entropy binds each wrap to its account.
        let entropy = blob(id.as_bytes());
        let mut out = CRYPT_INTEGER_BLOB::default();
        // SAFETY: every blob points at memory that outlives the call.
        // i18n-exempt: DPAPI's own description field
        unsafe { CryptProtectData(&input, windows::core::w!("Vector"), Some(&entropy), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }
            .map_err(|e| format!("CryptProtectData: {e}"))?; // i18n-exempt: logged
        Ok(vector_core::simd::hex::bytes_to_hex_string(&take(out)))
    }

    fn open(&self, id: &str, sealed: &str) -> Result<Zeroizing<[u8; 32]>, String> {
        let bytes = vector_core::simd::hex::hex_string_to_bytes_checked(sealed).ok_or("damaged wrap")?; // i18n-exempt: logged
        let input = blob(&bytes);
        let entropy = blob(id.as_bytes());
        let mut out = CRYPT_INTEGER_BLOB::default();
        // SAFETY: as in `seal`.
        unsafe { CryptUnprotectData(&input, None, Some(&entropy), None, None, CRYPTPROTECT_UI_FORBIDDEN, &mut out) }
            .map_err(|e| format!("CryptUnprotectData: {e}"))?; // i18n-exempt: logged
        let plain = take(out);
        let key: [u8; 32] = plain.as_slice().try_into().map_err(|_| "unwrapped key has the wrong length".to_string())?; // i18n-exempt: logged
        Ok(Zeroizing::new(key))
    }

    /// The wrap is the whole of it: dropping the row drops the key.
    fn forget(&self, _id: &str) {}
}
