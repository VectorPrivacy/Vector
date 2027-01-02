//! Storage on the web: the files this account keeps in the origin's store, by type, and
//! clearing them. Memory and the browser's own HTTP cache aren't this page's to weigh.

use std::collections::{HashMap, HashSet};

use vector_core::media::store;

fn ext_of(mime: &str) -> String {
    let ext = vector_core::crypto::extension_from_mime(mime);
    if ext.is_empty() { "bin".into() } else { ext }
}

/// Bytes by type.
pub fn distribution() -> HashMap<String, u64> {
    let mut out: HashMap<String, u64> = HashMap::new();
    for (mime, _, bytes) in vector_core::db::media_store::totals().unwrap_or_default() {
        *out.entry(ext_of(&mime)).or_default() += bytes;
    }
    out
}

fn total() -> u64 {
    store::kept_files().1
}

/// Everything kept, and what memory holds. Returns bytes freed.
pub async fn clear_all() -> Result<u64, String> {
    vector_core::db::scoped(async {
        let before = total();
        store::forget_where(|_| true).await;
        vector_core::media::ram::cache().clear();
        let _ = vector_core::db::miniapps::prune_dangling_miniapp_history();
        Ok(before.saturating_sub(total()))
    })
    .await
}

/// One slice: `cache`, or the files of `exts`. Returns bytes freed.
pub async fn clear_category(category: &str, exts: Vec<String>) -> Result<u64, String> {
    let cache = category == "cache";
    vector_core::db::scoped(async move {
        if cache {
            vector_core::media::ram::cache().clear();
            return Ok(0);
        }
        let set: HashSet<String> = exts.iter().map(|e| e.to_lowercase()).collect();
        if set.is_empty() {
            return Err(crate::t::settings_storage_no_types().into());
        }
        let before = total();
        store::forget_where(|mime| set.contains(&ext_of(mime))).await;
        let _ = vector_core::db::miniapps::prune_dangling_miniapp_history();
        Ok(before.saturating_sub(total()))
    })
    .await
}

/// What turning Keep Files off would delete: (files, bytes), and whether a download is running.
pub async fn kept_summary() -> (u64, u64, bool) {
    let (files, bytes) = store::kept_files();
    (files, bytes, super::attachments::any_running())
}

/// Keep Files on or off. Off deletes what it kept, so a file is kept or held, never both.
pub async fn set_keep_media(on: bool) -> Result<(), String> {
    vector_core::db::scoped(async move {
        let set = |on: bool| vector_core::db::set_sql_setting("keep_media".into(), on.to_string());
        if on {
            return set(true);
        }
        if super::attachments::any_running() {
            return Err(crate::t::settings_storage_keep_busy().into());
        }
        set(false)?;
        store::forget_where(|_| true).await;
        Ok(())
    })
    .await
}
