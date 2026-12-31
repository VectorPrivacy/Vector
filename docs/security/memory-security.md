# Vector — Memory Security Architecture

## Overview

Vector stores private keys using a memory-hardened vault designed to resist automated extraction tools, forensic imaging, and targeted reverse engineering. This document describes the protection layers, threat model analysis, and platform-specific hardening.

## Vault Architecture

Private keys are **never stored as they are** in process memory. The vault
(`crates/vector-core/src/crypto/guarded_key.rs`) does this instead:

1. The key is **XORed with the BLAKE3 hash of a 16 KiB prekey** taken from the vault's own random fill
2. The result is **XOR-split into 4 random shares**
3. The shares are stored as individual `usize` values scattered across **32 static arrays** of 4,096 entries, all randomly filled
4. Positions are derived from **ASLR addresses**, which change every launch, and never collide: each live key has its own lane of slots
5. Multipliers and round counts are derived from those addresses too, so the layout has **no fixed constants**

### Properties

- **Shielded** — opening the vault needs every one of the prekey's 131,072 bits exact, so a noisy or partial capture (cold boot, Rowhammer-style reads, torn dumps) gives an unrelated key
- **No heap allocations** — no pointers, no allocation metadata, no structural fingerprint
- **Alike arrays** — same size, all randomly filled, all receiving the same number of decoy writes
- **Decoys hide writes** — storing or clearing a key writes to every array, so the real writes sit among about 2,000 changed slots
- **Replaced keys are retired, not wiped in place** — changing the prekey makes the old shares useless without marking where they were
- **Reads write nothing** to the vault
- **No stack residue** — keys are used inside a closure (`with_key`, `with_keys`, `read`); the rebuilt key and the stack below it are zeroed when it returns

The arrays take 1 MiB on 64-bit and 512 KiB on 32-bit.

## Platform Hardening

Release builds apply these at startup (`crates/vector-app/src/harden.rs`). Builds that carry a measuring feature stay open to profilers.

| Platform | Protection |
|---|---|
| macOS | A debugger cannot attach (`PT_DENY_ATTACH`). Apple's `vmmap` and `heap` still can |
| Linux | Core dumps off (`RLIMIT_CORE=0`) |

Linux does not block memory reads: the call that does it (`PR_SET_DUMPABLE`) also makes the desktop portal refuse file pickers and screen sharing. Windows, Android and the web have no process hardening. Where the distribution sets Yama `ptrace_scope`, other programs of the same user still cannot attach.

## Threat Model

### Protected against

- **Info-stealers and automated memory scanners** — no key patterns, signatures or fixed layout to search for.
- **Forensic imaging tools** — without a Vector-specific extraction module, the key is not distinguishable from the vault's random data.
- **Noisy or partial captures** — the shield above needs the prekey bit-exact.
- **Easy memory capture** — Linux suppresses core dumps and macOS refuses a debugger. Linux memory reads are covered only by the system's own `ptrace` policy.

### Harder, not prevented

- **Source code plus snapshots of the vault alone** — the attacker must guess the load address. One correct guess opens every key.
- **Swap and hibernation** — the arrays can be written to disk, since nothing uses `mlock`. They hold only shielded shares, but a complete copy of them falls under the next section.

### Not protected against

- **Source code plus a clean, complete memory dump** — the key can be recovered, as any in-process secret can. A dump carries the image base, so the layout takes one derivation. The defence is stopping the dump being taken, which works only where the platform allows it.
- **Code running inside Vector's process** — injected code can ask the vault for the key.
- **Kernel or administrator access** — it can read memory, patch the program or catch the key while it is in use.
- **Keylogging** — capturing the PIN or password before it reaches the app bypasses all of this.

## Comparison with Other Messaging Applications

Signal Desktop ([`a8118faf`](https://github.com/signalapp/Signal-Desktop/tree/a8118faf0888682a53dc2cd5c11fcd0cc4a30573)), libsignal ([`a5e76674`](https://github.com/signalapp/libsignal/tree/a5e76674882a89bac1ed3f4a982120652966d21e)) and Telegram Desktop ([`ba4715a3`](https://github.com/telegramdesktop/tdesktop/tree/ba4715a3afc49554aef36a67335c519d05701162)) were read on 2026-03-23 and may have changed since.

| Protection | Vector | Signal Desktop | Telegram Desktop |
|---|---|---|---|
| Key splitting | Shielded, 4 XOR shares across 32 arrays | None | None |
| Memory obfuscation | Decoys, no fixed layout | None | None |
| Key zeroization | Keys, passwords, seeds | Symmetric cipher state only | DH exchange temporaries only |
| Process hardening | macOS `PT_DENY_ATTACH`, Linux core dumps off | None | None |

**Signal Desktop** stores identity keys in a [plain JavaScript `Map`](https://github.com/signalapp/Signal-Desktop/blob/a8118faf0888682a53dc2cd5c11fcd0cc4a30573/ts/SignalProtocolStore.preload.ts#L249) with no memory protection. At the Rust layer, libsignal's [`PrivateKey` derives `Copy`](https://github.com/signalapp/libsignal/blob/a5e76674882a89bac1ed3f4a982120652966d21e/rust/core/src/curve.rs#L236-L239) with no `Zeroize` or `Drop` — the raw `[u8; 32]` is freely duplicated on the stack without clearing. The `zeroize` crate exists in the workspace but is [not applied to any asymmetric key type](https://github.com/signalapp/libsignal/blob/a5e76674882a89bac1ed3f4a982120652966d21e/rust/core/Cargo.toml). Signal uses Electron's `safeStorage` for the database key at rest, but this is disk encryption — not memory hardening.

**Telegram Desktop** stores the MTProto auth key as a [plain `std::array<gsl::byte, 256>`](https://github.com/telegramdesktop/tdesktop/blob/ba4715a3afc49554aef36a67335c519d05701162/Telegram/SourceFiles/mtproto/mtproto_auth_key.h#L16-L63) with no custom destructor. The only [`OPENSSL_cleanse` usage](https://github.com/telegramdesktop/tdesktop/blob/ba4715a3afc49554aef36a67335c519d05701162/Telegram/SourceFiles/mtproto/details/mtproto_dc_key_creator.cpp#L368-L375) is in `DcKeyCreator::Attempt::~Attempt()` — cleaning DH exchange temporaries after the key has already been [copied into an unprotected `AuthKey`](https://github.com/telegramdesktop/tdesktop/blob/ba4715a3afc49554aef36a67335c519d05701162/Telegram/SourceFiles/mtproto/details/mtproto_dc_key_creator.cpp#L829-L839). No `mlock`, `mprotect`, anti-debug or memory hardening of any kind was found.

### Known limitations

- **Transient key exposure** — while signing or encrypting, the rebuilt 32-byte key exists on the stack for microseconds. The scrub and the patched nostr crate (volatile zeroing on `SecretKey::Drop`) narrow this window but do not remove it.
- **Fingerprint** — the arrays are a block of high-entropy static data that a memory scan can notice. It shows where the vault is, not what the key is.

## Additional Protections

Beyond the vault, Vector applies defense-in-depth:

- **Zeroize** — passwords, mnemonic seeds, nsec strings, and temporary key copies are overwritten with zeros immediately after use via the `zeroize` crate (volatile writes that resist compiler optimization).
- **Per-sign key reconstruction** — the signing interface rebuilds the key from the vault for each operation and keeps no `Keys` copy.
- **Signers** — with a NIP-46 remote signer or an Android signer app (NIP-55), the account's key never enters Vector at all.
