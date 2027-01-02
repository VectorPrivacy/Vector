# vector-core fuzz

Coverage-guided targets for what strangers' messages bring. Needs nightly and `cargo install cargo-fuzz`.

    cargo +nightly fuzz run components_wire -- -max_total_time=600
    cargo +nightly fuzz run components_json -- -max_total_time=600

A crash is saved under `fuzz/artifacts/`; reduce it with `cargo +nightly fuzz tmin <target> <file>`
and add it as a unit test next to the code.
