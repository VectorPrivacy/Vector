//! The Firefox Translations models: each direction's files, pinned by hash, and how a pair of
//! languages is reached (directly, or through English).

#[path = "catalog_data.rs"]
mod data;

pub use data::DIRECTIONS;

/// Firefox's CDN. Files are asked of Blossom servers by hash first; this is the fallback.
pub const MOZILLA_CDN: &str = "https://firefox-settings-attachments.cdn.mozilla.net";

/// The language every model translates to or from.
pub const PIVOT: &str = "en";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileKind {
    Model,
    Lex,
    Vocab,
    SrcVocab,
    TrgVocab,
}

#[derive(Debug)]
pub struct File {
    pub kind: FileKind,
    pub name: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub path: &'static str,
}

impl File {
    pub fn mozilla_url(&self) -> String {
        format!("{MOZILLA_CDN}/{}", self.path)
    }
}

/// `Phone` builds are Firefox's Android ones: smaller decoders, a little less accurate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Build {
    Main,
    Phone,
}

#[derive(Debug)]
pub struct Direction {
    pub from: &'static str,
    pub to: &'static str,
    pub build: Build,
    pub version: &'static str,
    pub files: &'static [File],
}

impl Direction {
    /// A stable name for its folder: `de-en`, `en-ja.phone`.
    pub fn id(&self) -> String {
        match self.build {
            Build::Main => format!("{}-{}", self.from, self.to),
            Build::Phone => format!("{}-{}.phone", self.from, self.to),
        }
    }

    pub fn size(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }

    pub fn file(&self, kind: FileKind) -> Option<&'static File> {
        self.files.iter().find(|f| f.kind == kind)
    }
}

/// The build of `from → to` a device should use: the phone one on phones where there is one.
pub fn direction(from: &str, to: &str, phone: bool) -> Option<&'static Direction> {
    let pair = || DIRECTIONS.iter().filter(move |d| d.from == from && d.to == to);
    let want = if phone { Build::Phone } else { Build::Main };
    pair().find(|d| d.build == want).or_else(|| pair().find(|d| d.build == Build::Main))
}

/// The directions `from → to` needs, in order: one, or two through English. None when either
/// side has no model.
pub fn route(from: &str, to: &str, phone: bool) -> Option<Vec<&'static Direction>> {
    if from == to {
        return None;
    }
    if let Some(d) = direction(from, to, phone) {
        return Some(vec![d]);
    }
    if from == PIVOT || to == PIVOT {
        return None;
    }
    Some(vec![direction(from, PIVOT, phone)?, direction(PIVOT, to, phone)?])
}

/// Every language some model reads or writes, English included, sorted by code.
pub fn languages() -> &'static [&'static str] {
    static ALL: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| {
        let mut v: Vec<&str> = DIRECTIONS.iter().flat_map(|d| [d.from, d.to]).collect();
        v.sort_unstable();
        v.dedup();
        v
    })
}

/// Whether `lang` can be translated into (and out of) at all.
pub fn known(lang: &str) -> bool {
    lang == PIVOT || DIRECTIONS.iter().any(|d| d.from == lang || d.to == lang)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_file_is_pinned() {
        for d in DIRECTIONS {
            assert!(d.file(FileKind::Model).is_some() && d.file(FileKind::Lex).is_some(), "{}", d.id());
            let vocabs = (d.file(FileKind::Vocab).is_some(), d.file(FileKind::SrcVocab).is_some(), d.file(FileKind::TrgVocab).is_some());
            assert!(matches!(vocabs, (true, false, false) | (false, true, true)), "{}", d.id());
            for f in d.files {
                assert!(f.sha256.len() == 64 && f.sha256.bytes().all(|b| b.is_ascii_hexdigit()), "{}", f.name);
                assert!(f.size > 0 && !f.path.is_empty());
            }
        }
    }

    #[test]
    fn pairs_route_through_english() {
        assert_eq!(route("de", "en", false).unwrap().len(), 1);
        let r = route("de", "ja", false).unwrap();
        assert_eq!((r[0].id().as_str(), r[1].id().as_str()), ("de-en", "en-ja"));
        assert_eq!(route("ja", "en", true).unwrap()[0].build, Build::Phone);
        assert_eq!(route("af", "en", true).unwrap()[0].build, Build::Main, "no phone build: the main one");
        assert!(route("en", "en", false).is_none());
        assert!(route("xx", "en", false).is_none());
        assert!(known("zh-Hant") && known("en") && !known("xx"));
    }
}
