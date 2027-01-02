//! Packs a signed app into an installer stub: what CI runs once the app's signature exists.
//!
//! `vector-seal <stub.exe> <app.exe> <app.exe.sig> <version> <arch> <out.exe> [pubkey]`
//!
//! The signature is the updater signer's `.sig` (base64 of the minisign text). With `pubkey`
//! (base64, as `payload::RELEASE_KEY`), the sealed file is opened and checked before it is kept.

// The installer's own format code, so the two can never disagree.
#[path = "../../src/payload.rs"]
#[allow(dead_code)]
mod payload;

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    if a.len() < 6 {
        eprintln!("usage: vector-seal <stub.exe> <app.exe> <app.exe.sig> <version> <arch> <out.exe> [pubkey]");
        std::process::exit(2);
    }
    let read = |p: &str| std::fs::read(p).unwrap_or_else(|e| panic!("read {p}: {e}"));
    let stub = read(&a[0]);
    if payload::find(&stub).is_ok() {
        panic!("{} already carries an app", a[0]);
    }
    let app = read(&a[1]);
    let sig = String::from_utf8(read(&a[2])).expect("signature text");
    let mut out = stub;
    out.extend(payload::seal(&app, sig.trim(), &a[3], &a[4]));
    if let Some(key) = a.get(6) {
        let opened = payload::find(&out).and_then(|p| p.open(key)).unwrap_or_else(|e| panic!("sealed installer fails its own check: {e:?}"));
        assert!(opened == app, "sealed app differs from the input");
    }
    std::fs::write(&a[5], &out).unwrap_or_else(|e| panic!("write {}: {e}", a[5]));
    println!("{}: {} bytes ({} app, packed into {})", a[5], out.len(), app.len(), out.len() - read(&a[0]).len());
}
