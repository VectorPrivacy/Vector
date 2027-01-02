//! The file types each picker offers, as the Tauri client's dialogs filter them.

use gpui::SharedString;

pub type Filters = Option<Vec<(SharedString, Vec<SharedString>)>>;

fn only(name: SharedString, extensions: &[&'static str]) -> Filters {
    Some(vec![(name, extensions.iter().map(|e| SharedString::from(*e)).collect())])
}

/// `chat.js` `startWallpaperChange`.
pub fn wallpaper() -> Filters {
    only(crate::t::picker_filter_images(), &["png", "jpg", "jpeg", "webp", "gif", "svg"])
}

/// `main.js` `pickImage`: an avatar or banner, a Community's icon or banner.
pub fn picture() -> Filters {
    only(crate::t::picker_filter_image(), &["png", "jpg", "jpeg", "gif", "webp"])
}

/// `pack-creator.js`: a pack's emoji and its logo.
pub fn pack_image() -> Filters {
    only(crate::t::picker_filter_image(), crate::backend::packs::IMPORT_EXTS)
}

/// A pack's emoji taken in bulk: pictures, or a zip of them.
pub fn pack_emoji() -> Filters {
    let exts: Vec<&str> = crate::backend::packs::IMPORT_EXTS.iter().copied().chain(["zip"]).collect();
    only(crate::t::picker_filter_image(), &exts)
}

/// `select_custom_notification_sound`.
pub fn sound() -> Filters {
    only(crate::t::picker_filter_audio(), &["mp3", "wav", "flac", "ogg", "oga", "opus", "m4a"])
}

/// The Library's Add Program: an executable on Windows, an app on macOS. Linux programs mostly
/// have no extension, so any file is offered there and checked once picked.
pub fn program() -> Filters {
    if cfg!(target_os = "linux") {
        None
    } else if cfg!(target_os = "macos") {
        only(crate::t::picker_filter_program(), &["app"])
    } else {
        only(crate::t::picker_filter_program(), &["exe"])
    }
}
