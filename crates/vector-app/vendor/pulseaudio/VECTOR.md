# pulseaudio 0.3.2 (vendored)

Changes:

- `PlaybackStream::underflows()`: how often the server has run the stream dry (upstream ignores `Underflow`).
- `PlaybackStream::set_buffer_attr()`: `SetPlaybackStreamBufferAttr`.
- The reactor polls again when a signal interrupts it (upstream ends the connection, as after
  `SIGSTOP`/`SIGCONT`).

The first two are for adapting a playback stream's buffer while it plays. Examples, dev-dependencies and the integration-test feature are dropped.
