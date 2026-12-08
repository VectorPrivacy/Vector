//! **voice_video_bot**: shares a video into a voice Channel as the bot's camera, with its sound.
//!
//! ```sh
//! VECTOR_NSEC=nsec1... cargo run -p vector_sdk --features video --example voice_video_bot -- <source> <voice channel id or name>
//! ```
//!
//! `<source>` is a file (`movie.mp4`), a live URL (`srt://…`, `rtmp://…`, an HLS playlist),
//! or an X display such as an Xvfb virtual screen (`:99`), shown without sound. `VIDEO_KIND=screen`
//! sends it as a shared screen instead: sharper text, fewer frames. ffmpeg must be on the PATH.

use std::time::Duration;

use vector_sdk::voice::{VideoKind, VideoSource};
use vector_sdk::VectorBot;

#[tokio::main]
async fn main() -> vector_sdk::Result<()> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: voice_video_bot <file | url | :display> <voice channel id or name>";
    let source = args.next().expect(usage);
    let channel = args.next().expect(usage);
    let kind = if std::env::var("VIDEO_KIND").is_ok_and(|k| k == "screen") { VideoKind::Screen } else { VideoKind::Camera };
    let source = VideoSource::parse(&source);

    let mut builder = VectorBot::builder().public();
    if let Ok(nsec) = std::env::var("VECTOR_NSEC") {
        builder = builder.nsec(nsec);
    }
    let bot = builder.build().await?;
    let listener = bot.clone();
    tokio::spawn(async move { listener.run(|_, _| async {}).await });

    let channel = find_channel(&bot, &channel).await;
    let call = bot.channel(&channel).join_voice().await?;
    let share = call.share_as(source, kind).await?;
    println!("sharing into {channel} as {}", bot.npub());
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            _ = tokio::time::sleep(Duration::from_secs(10)) => {
                println!("{} frames sent", share.frames_sent());
                if share.ended() {
                    println!("the source ended");
                    break;
                }
            }
        }
    }
    share.stop();
    call.leave().await;
    Ok(())
}

/// A channel id as given, or the id of the first channel whose name contains it, once the
/// Communities have synced.
async fn find_channel(bot: &VectorBot, wanted: &str) -> String {
    if wanted.len() == 64 && wanted.bytes().all(|b| b.is_ascii_hexdigit()) {
        return wanted.to_string();
    }
    let needle = wanted.to_lowercase();
    for _ in 0..60 {
        for community in bot.communities().await {
            for ch in community.channels().await {
                if ch.name().to_lowercase().contains(&needle) {
                    return ch.id().to_string();
                }
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    panic!("no channel named {wanted}");
}
