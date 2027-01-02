#![no_main]
use libfuzzer_sys::fuzz_target;
use vector_core::components::{component_from_json, decode, embed_from_json, encode, Components};

fuzz_target!(|data: &[u8]| {
    let Ok(v) = serde_json::from_slice::<serde_json::Value>(data) else { return };
    let _ = component_from_json(&v);
    let _ = embed_from_json(&v);
    if let Ok(tree) = Components::from_discord_json(&v) {
        let _ = tree.to_discord_json();
        let _ = decode(&encode(&tree));
    }
});
