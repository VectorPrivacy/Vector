# cpufeatures 0.3.2, patched

Upstream detects nothing on Windows ARM64, so `aes`, `polyval` and `sha2` 0.11 (and opurs's
`dotprod` kernels) ran in software there. `src/aarch64.rs` asks `IsProcessorFeaturePresent`.
