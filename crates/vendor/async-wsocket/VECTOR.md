# async-wsocket 0.17.0, patched

The only change is `tokio-tungstenite` 0.28 to 0.30, matching vector-core. nostr-sdk is held to
async-wsocket 0.17, and 0.28 would link a second tungstenite, sha1 and rand beside ours.
Drop this once nostr-sdk takes an async-wsocket on 0.30.
