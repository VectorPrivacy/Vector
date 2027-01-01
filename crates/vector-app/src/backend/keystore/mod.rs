//! This device's keystore for [`vector_core::device_key`]: Keychain on macOS, DPAPI on Windows,
//! the Secret Service on Linux, the Android Keystore. Probed once, off the UI thread; a device
//! without one keeps passwordless accounts as they were.

use vector_core::device_key::Keystore;
use zeroize::Zeroizing;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "android")]
mod android;

/// Register the probe. Cheap: the keystore is found on first use.
pub fn register() {
    vector_core::device_key::register(find);
    // Its push service names who wrote before the PIN is typed.
    #[cfg(target_os = "android")]
    vector_core::lock_names::keep();
}

/// Find it now, on a thread of its own, so no later caller waits on the probe.
pub fn warm() {
    // spawn-detached: probes the OS keystore once; owns no account state.
    let _ = std::thread::Builder::new().name("keystore-probe".into()).spawn(|| {
        let _ = vector_core::device_key::keystore();
        vector_core::vcache::warm();
    });
}

fn find() -> Option<Box<dyn Keystore>> {
    #[cfg(target_os = "macos")]
    return Some(Box::new(Secrets(macos::Keychain)));
    #[cfg(target_os = "windows")]
    return Some(Box::new(windows::Dpapi));
    #[cfg(target_os = "linux")]
    return linux::SecretService::probe().map(|s| Box::new(Secrets(s)) as Box<dyn Keystore>);
    #[cfg(target_os = "android")]
    return Some(Box::new(android::AndroidKeystore));
    #[allow(unreachable_code)]
    None
}

/// A store of named secrets that never leave it in the clear: Keychain, Secret Service.
#[allow(dead_code)]
trait SecretStore: Send + Sync {
    const NAME: &'static str;
    fn get(&self, id: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String>;
    /// Store `secret` under `id` unless one is there already; true when this one was stored.
    fn put(&self, id: &str, secret: &[u8]) -> Result<bool, String>;
    fn delete(&self, id: &str);
}

/// A key sealed under a random secret the store holds for its id: the store keeps 32 bytes
/// per account, the database keeps the sealed key.
#[allow(dead_code)]
struct Secrets<S>(S);

#[allow(dead_code)]
impl<S: SecretStore> Secrets<S> {
    fn secret(&self, id: &str, create: bool) -> Result<Zeroizing<[u8; 32]>, String> {
        let to_key = |s: Zeroizing<Vec<u8>>| -> Result<Zeroizing<[u8; 32]>, String> {
            let k: [u8; 32] = s.as_slice().try_into().map_err(|_| "stored secret has the wrong length".to_string())?; // i18n-exempt: logged
            Ok(Zeroizing::new(k))
        };
        let unreachable = |e: String| format!("{}: {e}", vector_core::device_key::UNREACHABLE);
        if let Some(s) = self.0.get(id).map_err(unreachable)? {
            return to_key(s);
        }
        if !create {
            return Err("no secret stored for this account".into()); // i18n-exempt: logged
        }
        let mut fresh = Zeroizing::new([0u8; 32]);
        rand::RngCore::fill_bytes(&mut rand::rngs::OsRng, fresh.as_mut());
        if self.0.put(id, fresh.as_ref())? {
            return Ok(fresh);
        }
        // Another process stored one first: that one stands.
        self.0.get(id)?.map(to_key).ok_or("the stored secret vanished")? // i18n-exempt: logged
    }
}

impl<S: SecretStore> Keystore for Secrets<S> {
    fn name(&self) -> &'static str {
        S::NAME
    }

    fn seal(&self, id: &str, key: &[u8; 32]) -> Result<String, String> {
        let secret = self.secret(id, true)?;
        let sealed = vector_core::crypto::encrypt_blob_with_key(key, &secret)?;
        Ok(vector_core::simd::hex::bytes_to_hex_string(&sealed))
    }

    fn open(&self, id: &str, sealed: &str) -> Result<Zeroizing<[u8; 32]>, String> {
        let secret = self.secret(id, false)?;
        let sealed = vector_core::simd::hex::hex_string_to_bytes_checked(sealed).ok_or("damaged wrap")?; // i18n-exempt: logged
        let key = Zeroizing::new(vector_core::crypto::decrypt_blob_with_key(&sealed, &secret).map_err(|_| "the stored secret does not open this wrap".to_string())?); // i18n-exempt: logged
        let key: [u8; 32] = key.as_slice().try_into().map_err(|_| "wrapped key has the wrong length".to_string())?; // i18n-exempt: logged
        Ok(Zeroizing::new(key))
    }

    fn forget(&self, id: &str) {
        self.0.delete(id);
    }
}

/// Labels the OS shows for an id: an account by the start of its npub, the cache by name.
#[allow(dead_code)]
fn label(id: &str) -> String {
    match id {
        vector_core::device_key::CACHE_ID => "Vector cache key".into(), // i18n-exempt: keychain item name
        npub => format!("Vector account key ({}…)", &npub[..npub.len().min(16)]), // i18n-exempt: keychain item name
    }
}

/// The service every Vector keystore entry sits under.
#[allow(dead_code)]
const SERVICE: &str = "io.vectorapp.device-key";

#[cfg(test)]
mod tests {
    /// Touches the real OS keystore, so it runs only where asked: `VECTOR_KEYSTORE_TEST=1`.
    #[test]
    fn the_platform_keystore_seals_opens_and_forgets() {
        if std::env::var_os("VECTOR_KEYSTORE_TEST").is_none() {
            return;
        }
        let ks = super::find().expect("this machine should have a keystore");
        // Open a kept wrap from another build: `VECTOR_KEYSTORE_READ=<id>:<wrap>`.
        if let Some(kept) = std::env::var("VECTOR_KEYSTORE_READ").ok() {
            let (id, sealed) = kept.split_once(':').expect("id:wrap");
            assert_eq!(*ks.open(id, sealed).unwrap(), [7u8; 32]);
            eprintln!("kept wrap opened");
            return;
        }
        let id = format!("npub1test{}", rand::random::<u32>());
        let sealed = ks.seal(&id, &[7u8; 32]).unwrap();
        assert_eq!(*ks.open(&id, &sealed).unwrap(), [7u8; 32]);
        let again = ks.seal(&id, &[8u8; 32]).unwrap();
        assert_eq!(*ks.open(&id, &again).unwrap(), [8u8; 32]);
        assert_eq!(*ks.open(&id, &sealed).unwrap(), [7u8; 32], "one secret per id, kept across seals");
        assert!(ks.open("npub1someoneelse", &sealed).is_err(), "a wrap opens only for its id");
        // Kept for an outside look at the item: `VECTOR_KEYSTORE_KEEP=1`.
        if std::env::var_os("VECTOR_KEYSTORE_KEEP").is_some() {
            eprintln!("kept keystore id {id}:{sealed}");
            return;
        }
        ks.forget(&id);
        if ks.name() != "dpapi" {
            assert!(ks.open(&id, &sealed).is_err(), "forgotten means gone");
        }
        eprintln!("keystore {} ok", ks.name());
    }
}
