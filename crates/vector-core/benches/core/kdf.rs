//! The PIN unlock's Argon2id: each path this processor has, beside the argon2 crate.

use std::time::Instant;

use vector_core::crypto::argon2id::{derive_with, Block, Engine};
use vector_core::crypto::{derive_key, Kdf};

const BLOCKS: usize = 150_000;
const PASSES: u32 = 10;
const RUNS: usize = 5;

fn median(mut run: impl FnMut()) -> f64 {
    let mut ms: Vec<f64> = (0..RUNS)
        .map(|_| {
            let at = Instant::now();
            run();
            at.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    ms.sort_by(f64::total_cmp);
    ms[RUNS / 2]
}

pub fn argon2id() {
    let (password, salt) = (b"123456", b"sixteen byte slt");
    let mut out = [0u8; 32];
    println!("\nArgon2id, 150 MB, {PASSES} passes, median of {RUNS}");
    let crate_ms = median(|| {
        let params = argon2::Params::new(BLOCKS as u32, PASSES, 1, Some(32)).unwrap();
        argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params)
            .hash_password_into(password, salt, &mut out)
            .unwrap();
        std::hint::black_box(&out);
    });
    println!("  {:<22} {crate_ms:8.0} ms", "argon2 crate");
    for engine in Engine::available() {
        let ms = median(|| {
            let mut memory: Vec<Block> = (0..BLOCKS).map(|_| Block::ZERO).collect();
            assert!(derive_with(engine, password, salt, PASSES, &mut memory, &mut out));
            std::hint::black_box(&out);
        });
        println!("  {:<22} {ms:8.0} ms  {:.2}x", format!("{engine:?}"), crate_ms / ms);
    }
    for (name, m, t) in [("in cache: 1 MB", 1024usize, 1500u32)] {
        for engine in Engine::available() {
            let ms = median(|| {
                let mut memory: Vec<Block> = (0..m).map(|_| Block::ZERO).collect();
                assert!(derive_with(engine, password, salt, t, &mut memory, &mut out));
            });
            println!("  TMP {name} {engine:?} {ms:.0} ms");
        }
        let ms = median(|| {
            let params = argon2::Params::new(m as u32, t, 1, Some(32)).unwrap();
            argon2::Argon2::new(argon2::Algorithm::Argon2id, argon2::Version::V0x13, params).hash_password_into(password, salt, &mut out).unwrap();
        });
        println!("  TMP {name} crate {ms:.0} ms");
    }
    let runtime = tokio::runtime::Runtime::new().expect("a runtime");
    let salt = Kdf::fresh();
    let ms = median(|| {
        std::hint::black_box(runtime.block_on(derive_key("123456", &salt)));
    });
    println!("  {:<22} {ms:8.0} ms  {:.2}x", "derive_key (unlock)", crate_ms / ms);
}
