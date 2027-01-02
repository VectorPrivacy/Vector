//! The Android Keystore (`DeviceKey.kt`): an AES-256-GCM key that never leaves the TEE, with
//! no authentication, so the background service opens accounts as the window does.

use jni::objects::{JByteArray, JClass, JValue};
use zeroize::Zeroizing;

pub struct AndroidKeystore;

/// Call a `DeviceKey` method taking (id, bytes) and returning bytes or null.
fn call(method: &str, id: &str, bytes: &[u8]) -> Result<Option<Zeroizing<Vec<u8>>>, String> {
    crate::android::utils::with_android_context(|env, ctx| {
        let err = |e: jni::errors::Error| format!("{e:?}");
        let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
        let name = env.new_string("io.vectorapp.DeviceKey").map_err(err)?;
        let class = env
            .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
            .and_then(|v| v.l())
            .map_err(err)?;
        let id = env.new_string(id).map_err(err)?;
        let input = env.byte_array_from_slice(bytes).map_err(err)?;
        let out = env
            .call_static_method(&JClass::from(class), method, "(Ljava/lang/String;[B)[B", &[JValue::Object(&id), JValue::Object(&input)])
            .and_then(|v| v.l());
        let out = match out {
            Ok(o) => o,
            Err(e) => {
                let _ = env.exception_clear();
                return Err(err(e));
            }
        };
        if out.is_null() {
            return Ok(None);
        }
        let array = JByteArray::from(out);
        let bytes = env.convert_byte_array(&array).map_err(err)?;
        Ok(Some(Zeroizing::new(bytes)))
    })
}

impl vector_core::device_key::Keystore for AndroidKeystore {
    fn name(&self) -> &'static str {
        "android-keystore"
    }

    fn seal(&self, id: &str, key: &[u8; 32]) -> Result<String, String> {
        let sealed = call("seal", id, key)?.ok_or("the Keystore refused to seal")?; // i18n-exempt: logged
        Ok(vector_core::simd::hex::bytes_to_hex_string(&sealed))
    }

    fn open(&self, id: &str, sealed: &str) -> Result<Zeroizing<[u8; 32]>, String> {
        let bytes = vector_core::simd::hex::hex_string_to_bytes_checked(sealed).ok_or("damaged wrap")?; // i18n-exempt: logged
        let plain = call("open", id, &bytes)?.ok_or("the Keystore holds no key that opens this wrap")?; // i18n-exempt: logged
        let key: [u8; 32] = plain.as_slice().try_into().map_err(|_| "unwrapped key has the wrong length".to_string())?; // i18n-exempt: logged
        Ok(Zeroizing::new(key))
    }

    fn forget(&self, id: &str) {
        let out = crate::android::utils::with_android_context(|env, ctx| {
            let err = |e: jni::errors::Error| format!("{e:?}");
            let loader = env.call_method(ctx, "getClassLoader", "()Ljava/lang/ClassLoader;", &[]).and_then(|v| v.l()).map_err(err)?;
            let name = env.new_string("io.vectorapp.DeviceKey").map_err(err)?;
            let class = env
                .call_method(&loader, "loadClass", "(Ljava/lang/String;)Ljava/lang/Class;", &[JValue::Object(&name)])
                .and_then(|v| v.l())
                .map_err(err)?;
            let id = env.new_string(id).map_err(err)?;
            env.call_static_method(&JClass::from(class), "forget", "(Ljava/lang/String;)V", &[JValue::Object(&id)])
                .map(drop)
                .map_err(err)
        });
        if let Err(e) = out {
            vector_core::log_warn!("[Device protection] Keystore entry not removed: {e}");
        }
    }
}
