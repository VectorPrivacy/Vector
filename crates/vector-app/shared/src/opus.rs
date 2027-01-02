//! Opus as the app uses it: opurs, libopus ported to Rust. Starts as libopus does (VBR held
//! near the target) and reads an empty payload as a lost packet, as libopus reads one.

pub use opurs::{Application, Bitrate, Channels, Decoder, Encoder, Error, InbandFec, Input, PacketLoss};
use opurs::SampleRate;

pub fn encoder(rate: u32, channels: Channels, application: Application) -> Result<Encoder, Error> {
    Encoder::new(SampleRate::try_from(rate as i32)?, channels, application)
}

pub fn decoder(rate: u32, channels: Channels) -> Result<Decoder, Error> {
    Decoder::new(SampleRate::try_from(rate as i32)?, channels)
}

pub fn bitrate(bits_per_second: u32) -> Result<Bitrate, String> {
    Bitrate::try_from(bits_per_second).map_err(|e| format!("opus bitrate: {e}"))
}

pub fn loss(percent: u32) -> Result<PacketLoss, String> {
    u8::try_from(percent)
        .ok()
        .and_then(|p| PacketLoss::try_from(p).ok())
        .ok_or_else(|| format!("opus loss: {percent}%"))
}

pub fn received(packet: &[u8]) -> Input<'_> {
    if packet.is_empty() { Input::Lost } else { Input::Packet(packet) }
}

/// The frame before `next`, from the copy `next` carries.
pub fn recovering(next: &[u8]) -> Input<'_> {
    if next.is_empty() { Input::Lost } else { Input::Fec(next) }
}
