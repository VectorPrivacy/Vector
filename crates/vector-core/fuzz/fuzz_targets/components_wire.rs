#![no_main]
use libfuzzer_sys::fuzz_target;
use vector_core::components::{decode, encode};

fuzz_target!(|data: &[u8]| {
    if let Ok(tree) = decode(data) {
        // What decodes must survive the way back out and in again.
        let _ = tree.to_discord_json();
        let _ = decode(&encode(&tree));
    }
});
