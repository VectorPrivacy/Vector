//! Compiled-in assets. `icons/` is the Tauri client's own icon folder, so an icon it adds or
//! redraws reaches this client on the next build (`build.rs` copies it); `ui/` holds what the Svelte markup inlines.

use std::borrow::Cow;

use anyhow::Result;
use gpui::{AssetSource, SharedString};
use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "$OUT_DIR/icons"]
struct SharedIcons;

#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/assets/icons"]
struct UiIcons;

mod twemoji {
    include!(concat!(env!("OUT_DIR"), "/twemoji_index.rs"));
    pub static BLOB: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/twemoji.br"));

    pub fn get(name: &str) -> Option<Vec<u8>> {
        let i = TWEMOJI.binary_search_by(|(n, ..)| n.cmp(&name)).ok()?;
        let (_, start, len) = TWEMOJI[i];
        let mut packed = &BLOB[start as usize..(start + len) as usize];
        let mut svg = Vec::with_capacity(len as usize * 3);
        brotli_decompressor::BrotliDecompress(&mut packed, &mut svg).ok()?;
        Some(svg)
    }
}

#[derive(RustEmbed)]
#[folder = "$CARGO_MANIFEST_DIR/assets/fonts"]
struct Fonts;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(file) = path.strip_prefix(crate::pic::SEALED) {
            return Ok(Some(Cow::Owned(crate::pic::read(file)?)));
        }
        if let Some(p) = path.strip_prefix("twemoji/") {
            return Ok(twemoji::get(p).map(Cow::Owned));
        }
        let file = if let Some(p) = path.strip_prefix("icons/") {
            SharedIcons::get(p)
        } else if let Some(p) = path.strip_prefix("ui/") {
            UiIcons::get(p)
        } else {
            None
        };
        Ok(file.map(|f| f.data))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let names: Vec<SharedString> = if path.starts_with("icons") {
            SharedIcons::iter()
                .map(|p| format!("icons/{p}").into())
                .collect()
        } else {
            UiIcons::iter().map(|p| format!("ui/{p}").into()).collect()
        };
        Ok(names)
    }
}

pub fn fonts() -> Vec<Cow<'static, [u8]>> {
    // CoreText refuses anything that isn't a font, so the folder's README must not reach it.
    Fonts::iter()
        .filter(|name| name.ends_with(".ttf") || name.ends_with(".otf"))
        .filter_map(|name| Fonts::get(&name).map(|f| f.data))
        .collect()
}

#[cfg(windows)]
pub fn inter() -> Vec<Cow<'static, [u8]>> {
    ["Inter-Regular.otf", "Inter-Medium.otf", "Inter-SemiBold.otf", "Inter-Bold.otf"].iter().filter_map(|n| Fonts::get(n).map(|f| f.data)).collect()
}

pub fn twemoji_names() -> impl Iterator<Item = &'static str> {
    twemoji::TWEMOJI.iter().map(|(n, ..)| *n)
}

#[cfg(test)]
mod tests {
    use gpui::AssetSource as _;

    #[test]
    fn every_twemoji_unpacks_to_its_source_file() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/shared/ui");
        let mut seen = std::collections::HashSet::new();
        for dir in ["twemoji/svg", "noto-emoji"] {
            for entry in std::fs::read_dir(format!("{root}/{dir}")).unwrap() {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                if !name.ends_with(".svg") || !seen.insert(name.clone()) {
                    continue;
                }
                let got = super::Assets.load(&format!("twemoji/{name}")).unwrap().unwrap();
                assert_eq!(&*got, &std::fs::read(entry.path()).unwrap()[..], "{name}");
            }
        }
        let n = seen.len();
        assert_eq!(n, super::twemoji_names().count());
        assert!(super::Assets.load("twemoji/not-an-emoji.svg").unwrap().is_none());
    }
}
