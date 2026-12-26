//! `RUSTC_WRAPPER` for a build that records Vector or uses the recording (`vector.prof.gz`).
//!
//! Cargo names a crate by its target and profile among other things. This names it by package and
//! version alone, so that a function has one symbol in the recording, made on Linux, and in a
//! release for a phone. With `VECTOR_PROFILES` set to a folder holding `<target>.profdata`, or
//! `host.profdata` for a build without `--target`, rustc also optimises by that recording.
//!
//! Not every crate: number crunching is tuned by hand, and a recording of the interface says little
//! about it.

use std::{env, ffi::OsString, path::Path, process::Command};

/// Number crunching. `record.sh` also drops these crates' functions compiled into another crate.
const AS_USUAL: &str = include_str!("as-usual.txt");

fn main() {
    let mut args = env::args_os().skip(1);
    let rustc = args.next().expect("cargo passes rustc first");
    let mut args: Vec<OsString> = args.collect();
    if let (Ok(name), Ok(version)) = (env::var("CARGO_PKG_NAME"), env::var("CARGO_PKG_VERSION")) {
        let is = |a: &OsString, start: &str| a.to_str().is_some_and(|a| a.starts_with(start));
        for a in args.iter_mut().filter(|a| is(a, "metadata=")) {
            *a = format!("metadata={name}-{version}").into();
        }
        // What runs during the build was never recorded.
        let ships = !args.iter().any(|a| is(a, "build_script_") || is(a, "proc-macro"));
        let tuned = name != "vector-core" && !AS_USUAL.lines().any(|c| c == name);
        let target = args.iter().position(|a| a == "--target").and_then(|i| args.get(i + 1));
        let mut file = target.cloned().unwrap_or("host".into());
        file.push(".profdata");
        let profile = env::var_os("VECTOR_PROFILES").map(|dir| Path::new(&dir).join(file));
        if let Some(profile) = profile.filter(|p| ships && p.exists()) {
            // By default LLVM builds all but the hottest code for size, in every crate linked with a
            // recorded one. Most crates have code the recording never ran: no news.
            args.push("-Cllvm-args=-pgso=false -pgo-warn-missing-function=false -no-pgo-warn-mismatch".into());
            if tuned {
                let mut used = OsString::from("-Cprofile-use=");
                used.push(profile);
                args.push(used);
            }
        }
    }
    let status = Command::new(rustc).args(args).status().expect("rustc runs");
    std::process::exit(status.code().unwrap_or(1));
}
