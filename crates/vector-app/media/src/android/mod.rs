//! The desktop client's JNI glue for calls and the microphone, compiled from its sources, over
//! the activity and services in `crates/vector-app/android`.

#[path = "../../../shared/src/android/utils.rs"]
#[allow(dead_code)]
pub mod utils;
#[path = "../../../shared/src/android/permissions.rs"]
pub mod permissions;
#[path = "../../../shared/src/android/call_audio.rs"]
#[allow(dead_code)]
pub mod call_audio;
#[path = "../../../shared/src/android/call_service.rs"]
pub mod call_service;
#[path = "../../../shared/src/android/incoming_call.rs"]
#[allow(dead_code)]
pub mod incoming_call;
#[path = "../../../shared/src/android/storage.rs"]
#[allow(dead_code)]
pub mod storage;
#[path = "../../../shared/src/android/biometric.rs"]
pub mod biometric;
#[path = "../../../shared/src/android/external_signer.rs"]
pub mod external_signer;
#[path = "../../../shared/src/android/updates.rs"]
pub mod updates;
pub mod background_sync;

use utils::with_android_context;
