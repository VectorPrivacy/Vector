//! A link whose page holds a video, resolved to the file that plays inside its link card.
//! A site is a [`Provider`] variant: `detect` names it from a link, `resolve` finds the file.

use super::{sitevideo, xpost};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Provider {
    /// An X post, by id.
    X(String),
    /// A post on another site, by what its link names.
    Site(sitevideo::Source),
}

pub struct Found {
    /// An MP4 or HLS URL the card player takes.
    pub video_url: String,
    pub poster: Option<String>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    /// The card's title and description; a page's own metadata fills what is `None`.
    pub title: Option<String>,
    pub description: Option<String>,
    /// The site's origin and favicon, for the card's header.
    pub domain: String,
    pub favicon: Option<String>,
    pub duration: Option<f64>,
}

pub fn detect(url: &str) -> Option<Provider> {
    xpost::id(url).map(Provider::X).or_else(|| sitevideo::detect(url).map(Provider::Site))
}

impl Provider {
    /// Distinct per post, for the caches that hold what `resolve` found.
    pub fn key(&self) -> String {
        match self {
            Provider::X(id) => format!("x:{id}"),
            Provider::Site(s) => format!("{s:?}"),
        }
    }
}

/// `Ok(None)`: the page has no playable video, so its link stays an ordinary card.
pub async fn resolve(p: Provider) -> Result<Option<Found>, String> {
    match p {
        Provider::X(id) => Ok(xpost::resolve(id).await?.map(|f| Found {
            video_url: f.mp4,
            poster: f.poster,
            width: f.width,
            height: f.height,
            title: Some(format!("{} (@{})", f.name, f.handle)),
            description: Some(f.text),
            domain: "https://x.com/".into(),
            favicon: Some("https://abs.twimg.com/favicons/twitter.3.ico".into()),
            duration: None,
        })),
        Provider::Site(s) => {
            let (domain, favicon) = s.site();
            Ok(sitevideo::resolve(s).await.ok().map(|f| Found {
                video_url: f.mp4,
                poster: f.poster,
                width: f.width,
                height: f.height,
                title: f.title,
                description: f.description,
                domain,
                favicon: Some(favicon),
                duration: f.duration,
            }))
        }
    }
}
