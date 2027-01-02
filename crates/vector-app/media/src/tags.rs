//! An audio file's tags as the player shows them: `get_audio_metadata`, with the cover art
//! kept as bytes for a native image rather than a data URI.

use crate::audio_engine::AudioInput;

pub struct Meta {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub cover: Option<Vec<u8>>,
    pub lyrics: Option<crate::lyrics::Lyrics>,
    pub year: Option<u16>,
    pub chapters: Vec<crate::chapters::Chapter>,
}

/// None when the file has nothing worth showing: no title, art, lyrics or chapters.
pub fn read(input: &AudioInput) -> Result<Option<Meta>, String> {
    let tags = vector_tags::read(input.open()?).map_err(|e| format!("Failed to read tags: {e}"))?;
    let mp3 = input.extension().as_deref() == Some("mp3");
    let lyrics = crate::lyrics::read(&tags, mp3);
    let chapters = crate::chapters::read(&tags, mp3);
    let Some(tag) = tags.tags.into_iter().next() else {
        return Ok(None);
    };
    let vector_tags::Tag { title, artist, album, year, cover, .. } = tag;
    if title.is_none() && cover.is_none() && lyrics.is_none() && chapters.is_empty() {
        return Ok(None);
    }
    Ok(Some(Meta { title, artist, album, cover, lyrics, year, chapters }))
}
