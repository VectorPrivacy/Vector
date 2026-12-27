use aes_gcm::aead::{Aead, KeyInit};
use sha2::{Digest, Sha256};

cpufeatures::new!(crypto, "aes", "sha2");

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn main() {
    assert!(crypto::get(), "the ARMv8 cryptography instructions were not detected");
    // NIST GCM test case 14: AES-256, zero key, nonce and one zero block.
    let gcm = aes_gcm::Aes256Gcm::new(&[0u8; 32].into());
    let out = gcm.encrypt(&[0u8; 12].into(), [0u8; 16].as_slice()).unwrap();
    assert_eq!(hex(&out), "cea7403d4d606b6e074ec5d3baf39d18d0d1c8a799996bf0265b98b5d48ab919");
    assert_eq!(hex(&Sha256::digest(b"abc")), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    let mut buf = vec![7u8; 1 << 20];
    let t = std::time::Instant::now();
    for _ in 0..64 {
        buf = gcm.encrypt(&[1u8; 12].into(), &buf[..1 << 20]).unwrap();
    }
    println!("AES-256-GCM {:.0} MB/s", 64.0 * 1.048576 / t.elapsed().as_secs_f64());
    println!("ok");
}
