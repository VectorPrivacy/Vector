//! The freedesktop Secret Service (GNOME Keyring, KWallet 6, KeePassXC), or the portal's file
//! keyring inside a sandbox. Unlocked with the login on a normal desktop.

use zeroize::Zeroizing;

pub struct SecretService;

fn attributes(id: &str) -> [(&'static str, &str); 2] {
    [("application", "io.vectorapp"), ("vector-device-key", id)]
}

fn block<T>(f: impl std::future::Future<Output = T>) -> T {
    futures::executor::block_on(f)
}

async fn keyring() -> Result<oo7::Keyring, String> {
    let keyring = oo7::Keyring::new().await.map_err(|e| format!("Secret Service: {e}"))?; // i18n-exempt: logged
    keyring.unlock().await.map_err(|e| format!("Secret Service unlock: {e}"))?; // i18n-exempt: logged
    Ok(keyring)
}

impl SecretService {
    /// Present when a Secret Service with a default collection answers.
    pub fn probe() -> Option<Self> {
        match block(oo7::Keyring::new()) {
            Ok(_) => Some(Self),
            Err(e) => {
                vector_core::log_info!("[Device protection] no Secret Service: {e}");
                None
            }
        }
    }
}

impl super::SecretStore for SecretService {
    const NAME: &'static str = "secret-service";

    fn get(&self, id: &str) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
        block(async {
            let keyring = keyring().await?;
            let items = keyring.search_items(&attributes(id)).await.map_err(|e| e.to_string())?;
            let Some(item) = items.into_iter().next() else { return Ok(None) };
            item.unlock().await.map_err(|e| e.to_string())?;
            let secret = item.secret().await.map_err(|e| e.to_string())?;
            Ok(Some(Zeroizing::new(secret.as_bytes().to_vec())))
        })
    }

    fn put(&self, id: &str, secret: &[u8]) -> Result<bool, String> {
        block(async {
            let keyring = keyring().await?;
            if !keyring.search_items(&attributes(id)).await.map_err(|e| e.to_string())?.is_empty() {
                return Ok(false);
            }
            keyring
                .create_item(&super::label(id), &attributes(id), oo7::Secret::blob(secret), false)
                .await
                .map_err(|e| e.to_string())?;
            Ok(true)
        })
    }

    fn delete(&self, id: &str) {
        let out = block(async {
            let keyring = keyring().await?;
            keyring.delete(&attributes(id)).await.map_err(|e| e.to_string())
        });
        if let Err(e) = out {
            vector_core::log_warn!("[Device protection] Secret Service item not removed: {e}");
        }
    }
}
