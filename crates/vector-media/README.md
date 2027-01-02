# vector-media

Headless media for [Vector](https://vectorapp.io): hear and speak in Vector's voice Channels from
a program with no microphone or speaker, such as a bot or a server.

Audio arrives as 48 kHz mono PCM, one 20 ms frame per speaker, and goes out from PCM you queue,
mono or stereo, encoded with Opus at a bitrate you choose and paced in real time. It speaks the same wire format as the Vector app, and
one process can be in many calls at once, each with its own engine.

Most programs want this through [`vector_sdk`](https://crates.io/crates/vector_sdk)'s `voice`
feature, which adds `channel.join_voice()`. Use this crate directly to build a client of your own
on [`vector-core`](https://crates.io/crates/vector-core):

```rust,ignore
vector_media::install();                                   // once per process
vector_core::calls::voice::join_also(&community_id, &channel_id).await?;
let engine = vector_media::engine_in(&channel_id).unwrap();   // this call's media
engine.say(&tone);                                         // queue 48 kHz mono samples
engine.say_stereo(&music);                                 // or stereo, left then right
engine.set_bitrate(128);                                   // kbit/s; 64 until set
while let Some(frame) = engine.listen().await {            // None once the call ends
    // frame.pcm: 960 samples; empty when frame.endpoint stopped being heard
}
```

What a program falls behind on, it loses oldest first. `say` returns false and `finished`
resolves false once the call has ended (left, or a moderator disconnected or moved the bot).

## Video

The `video` feature sends a camera or a shared screen into a call: from a file, a live stream or
an X display through ffmpeg (`video::share`, which needs `ffmpeg` on the PATH), or from pictures
the program draws (`video::share_frames`). One ffmpeg decodes both the pictures and the sound;
encoding is Vector's own H.264 sender, so the call's rate controller steers size, frame rate and
bitrate without restarting the source. Each call a process is in takes its own share.

A URL source is fetched by ffmpeg directly, outside Tor or I2P, so it is refused under those unless
the program allows realtime outside the network (`vector_core::transport::realtime::allow_always`).
URLs may only use network protocols: ffmpeg is told never to read local files for them.

OpenH264 is compiled from Cisco's source. Cisco's patent licence covers only the binaries Cisco
distributes, so a program shipped with this feature carries no H.264 patent licence from Cisco.

Opus is [opurs](https://github.com/dignifiedquire/opurs), libopus ported to Rust, so no C
toolchain is needed for it.

License: MIT.
