//! Calls. The platform-free half (wire format, jitter buffer, rate control) is the
//! `vector-calls` crate, re-exported here; with the `calls` feature, the session and
//! its video track run here too, over whatever a client plugs into [`platform`](crate::calls::platform).

pub use vector_calls::*;

#[cfg(feature = "h264")]
pub mod h264;
#[cfg(feature = "calls")]
pub mod i420;
#[cfg(feature = "calls")]
pub mod platform;
#[cfg(feature = "calls")]
pub mod session;
#[cfg(feature = "calls")]
pub mod settings;
#[cfg(feature = "calls")]
pub mod video;
#[cfg(feature = "calls")]
pub mod voice;
#[cfg(all(feature = "calls", feature = "xdc"))]
pub mod party;

/// The Main Menu's switches: remembered for every call, and applied to the one under way.
#[cfg(feature = "calls")]
pub async fn set_mic(s: settings::MicState) -> Result<(), String> {
    let was = settings::mic_state();
    settings::remember_mic(s);
    #[cfg(feature = "xdc")]
    party::follow(was, s);
    #[cfg(not(feature = "xdc"))]
    let _ = was;
    if session::snapshot().is_some() {
        session::set_deafened(s.deafened).await?;
        if !s.deafened {
            session::set_muted(s.muted).await?;
        }
    } else if voice::channel_snapshot().is_some() {
        voice::set_deafened(s.deafened)?;
        voice::set_muted(s.muted)?;
    }
    Ok(())
}

/// How much to send of our screen and camera: remembered, and applied to the calls under way.
#[cfg(feature = "calls")]
pub fn set_video_choice(choice: settings::VideoChoice) -> Result<(), String> {
    settings::remember_video(choice)?;
    session::apply_video_choice(choice);
    voice::apply_video_choice(choice);
    Ok(())
}
