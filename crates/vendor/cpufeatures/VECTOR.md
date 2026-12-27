# cpufeatures 0.3.1, patched

Upstream detects nothing on Windows ARM64, so `aes`, `polyval` and `sha2` 0.11 ran in software
there. `src/aarch64.rs` asks `IsProcessorFeaturePresent` for the ARMv8 cryptography instructions.
