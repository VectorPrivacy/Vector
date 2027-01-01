//! Backup copies made behind a send. The message names where they will be served, and a later
//! run finishes any this one couldn't.

use crate::signer::ActiveSigner;
use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Sealed at rest: it ties the account to its blobs.
pub(crate) const SETTING: &str = "pending_mirrors";
/// Uploads one account can owe copies of, oldest dropped first.
const MAX_OWED: usize = 64;
/// Past this the primary and the author's server list have to do.
const KEEP_SECS: u64 = 7 * 24 * 60 * 60;
/// Launches that try again before giving up.
const MAX_RUNS: u8 = 3;
/// The wait before each try within one run.
#[cfg(not(test))]
const TRIES: [Duration; 3] = [Duration::ZERO, Duration::from_secs(5), Duration::from_secs(60)];
#[cfg(test)]
const TRIES: [Duration; 3] = [Duration::ZERO, Duration::from_millis(20), Duration::from_millis(40)];
/// Keeps the catching up clear of the boot burst.
const RESUME_AFTER: Duration = if cfg!(test) { Duration::from_millis(10) } else { Duration::from_secs(20) };
/// Per server and try. Nothing waits on it, so a large file gets its time.
const BUDGET: Duration = Duration::from_secs(30);

#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq)]
struct Owed {
    url: String,
    servers: Vec<String>,
    since: u64,
    #[serde(default)]
    runs: u8,
}

#[derive(Default)]
struct Live {
    /// Uploads being copied right now.
    copying: Mutex<HashSet<String>>,
    /// Servers whose last copy failed: still tried, but not named in messages.
    failing: Mutex<HashSet<String>>,
}

fn live() -> Arc<Live> {
    crate::db::current_session().scoped::<Live, Live>()
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn load() -> Vec<Owed> {
    crate::db::settings::get_sql_setting(SETTING.to_string())
        .ok()
        .flatten()
        .and_then(|row| serde_json::from_str(&crate::crypto::maybe_decrypt_text(&row)).ok())
        .unwrap_or_default()
}

fn save(owed: &[Owed]) -> Result<(), String> {
    if owed.is_empty() {
        return crate::db::settings::remove_setting(SETTING);
    }
    let json = serde_json::to_string(owed).map_err(|e| e.to_string())?;
    let _seal = crate::crypto::gate::sealing();
    let sealed = crate::crypto::maybe_encrypt_text(&json)?;
    crate::db::settings::set_sql_setting(SETTING.to_string(), sealed)
}

fn edit<R>(f: impl FnOnce(&mut Vec<Owed>) -> R) -> R {
    // Process-wide: a task from an earlier session of the same account writes the same row.
    static LOCK: Mutex<()> = Mutex::new(());
    let _one = locked(&LOCK);
    let mut owed = load();
    let before = owed.clone();
    let out = f(&mut owed);
    if owed != before {
        if let Err(e) = save(&owed) {
            crate::log_warn!("[Blossom Mirror] couldn't record the copies owed: {e}");
        }
    }
    out
}

fn still_owed(url: &str) -> bool {
    load().iter().any(|o| o.url == url)
}

/// Start copying `source_url` to up to `max_copies` of the other servers and return at once, with
/// where the copies will be served: a blob sits at its server plus hash (BUD-01), so a message can
/// name them while they are still on their way.
pub fn mirror_behind(
    signer: ActiveSigner,
    source_url: &str,
    server_urls: &[String],
    max_copies: usize,
    already_held_by: &[String],
) -> Vec<String> {
    let servers: Vec<String> = crate::blossom::mirror_targets(source_url, server_urls, max_copies, already_held_by)
        .iter()
        .map(ToString::to_string)
        .collect();
    if servers.is_empty() {
        return Vec::new();
    }
    let named: Vec<String> = {
        let live = live();
        let failing = locked(&live.failing);
        servers.iter().filter(|s| !failing.contains(*s)).cloned().collect()
    };
    let expected = crate::blossom::hash_swap_candidates(source_url, &named);
    let owed = Owed { url: source_url.to_string(), servers, since: crate::clock::timestamp().as_secs(), runs: 0 };
    edit(|all| {
        all.retain(|o| o.url != owed.url);
        all.push(owed.clone());
        let over = all.len().saturating_sub(MAX_OWED);
        all.drain(..over);
    });
    crate::db::spawn_bound(copy(signer, owed));
    expected
}

async fn copy(signer: ActiveSigner, owed: Owed) {
    let live = live();
    if !locked(&live.copying).insert(owed.url.clone()) {
        return;
    }
    let mut left = owed.servers.clone();
    let mut stopped = false;
    for wait in TRIES {
        if !wait.is_zero() {
            crate::rt::time::sleep(wait).await;
        }
        if !crate::db::current_session().is_live() || !still_owed(&owed.url) {
            stopped = true;
            break;
        }
        let targets: Vec<String> = crate::blossom::mirror_targets(&owed.url, &left, left.len(), &[])
            .iter()
            .map(ToString::to_string)
            .collect();
        let made = crate::blossom::mirror_blob_to_servers(
            signer.clone(), &owed.url, targets.clone(), targets.len(), BUDGET, &[],
        )
        .await;
        if !still_owed(&owed.url) {
            // Deleted while copying: no copy may outlive the file.
            crate::blossom::delete_blobs_best_effort(signer.clone(), made);
            stopped = true;
            break;
        }
        let (done, rest): (Vec<String>, Vec<String>) =
            targets.into_iter().partition(|t| made.iter().any(|m| same_origin(m, t)));
        {
            let mut failing = locked(&live.failing);
            done.iter().for_each(|s| {
                failing.remove(s);
            });
        }
        left = rest;
        if left.is_empty() {
            break;
        }
    }
    if !stopped {
        locked(&live.failing).extend(left.iter().cloned());
        edit(|all| {
            if left.is_empty() {
                all.retain(|o| o.url != owed.url);
            } else if let Some(o) = all.iter_mut().find(|o| o.url == owed.url) {
                o.servers = left;
            }
        });
    }
    locked(&live.copying).remove(&owed.url);
}

fn same_origin(a: &str, b: &str) -> bool {
    matches!((url::Url::parse(a), url::Url::parse(b)), (Ok(a), Ok(b)) if a.origin() == b.origin())
}

/// A deleted file is owed no more copies.
pub(crate) fn forget(urls: &[String]) {
    let hashes: HashSet<String> = urls.iter().filter_map(|u| crate::blossom::blob_hash(u)).collect();
    if hashes.is_empty() {
        return;
    }
    edit(|all| all.retain(|o| crate::blossom::blob_hash(&o.url).is_none_or(|h| !hashes.contains(&h))));
}

/// Finish the copies an earlier run left owing. Call once per session.
pub(crate) fn resume() {
    crate::db::spawn_bound(async {
        crate::rt::time::sleep(RESUME_AFTER).await;
        let now = crate::clock::timestamp().as_secs();
        let due = edit(|all| {
            all.retain(|o| o.runs < MAX_RUNS && now.saturating_sub(o.since) < KEEP_SECS);
            all.iter_mut().for_each(|o| o.runs += 1);
            all.clone()
        });
        if due.is_empty() {
            return;
        }
        let Ok(signer) = crate::signer::active_signer() else { return };
        for owed in due {
            crate::signer::unprompted(copy(signer.clone(), owed)).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use nostr_sdk::prelude::{Keys, ToBech32};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const HASH: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn account() -> std::sync::MutexGuard<'static, ()> {
        let guard = crate::db::DB_TEST_GUARD.lock().unwrap_or_else(|e| e.into_inner());
        crate::db::close_database();
        crate::db::clear_id_caches();
        let account = Keys::generate().public_key().to_bech32().unwrap();
        crate::db::set_app_data_dir(crate::db::shared_test_data_dir().to_path_buf());
        std::fs::create_dir_all(crate::db::shared_test_data_dir().join(&account)).unwrap();
        crate::db::set_current_account(account.clone()).unwrap();
        crate::db::init_database(&account).unwrap();
        guard
    }

    /// A media server on loopback that refuses its first `refuse` mirror requests, then takes them.
    async fn server(refuse: usize) -> (String, Arc<AtomicUsize>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}/", listener.local_addr().unwrap());
        let asked = Arc::new(AtomicUsize::new(0));
        let (seen, own) = (asked.clone(), base.clone());
        // spawn-detached: a test's own server.
        tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let (seen, own) = (seen.clone(), own.clone());
                // One task each: a connection the client opens and leaves idle must not hold up the next.
                // spawn-detached: a test's own server.
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    let mut chunk = [0u8; 4096];
                    // A request is in once its head is, plus the JSON body a mirror sends.
                    while let Ok(n @ 1..) = sock.read(&mut chunk).await {
                        request.extend_from_slice(&chunk[..n]);
                        let text = String::from_utf8_lossy(&request);
                        if text.contains("\r\n\r\n") && (!text.starts_with("PUT") || text.ends_with('}')) {
                            break;
                        }
                    }
                    let (status, body) = if !request.starts_with(b"PUT /mirror") {
                        ("200 OK", String::new())
                    } else if seen.fetch_add(1, Ordering::SeqCst) < refuse {
                        ("500 Internal Server Error", String::new())
                    } else {
                        ("200 OK", format!(r#"{{"url":"{own}{HASH}","sha256":"{HASH}"}}"#))
                    };
                    let reply = format!("HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                    let _ = sock.write_all(reply.as_bytes()).await;
                });
            }
        });
        (base, asked)
    }

    async fn settle(done: impl Fn() -> bool) {
        // Returns as soon as it is done: the bound is only for a loaded runner.
        for _ in 0..3000 {
            if done() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("the copying never settled");
    }

    fn send(server: &str) -> Vec<String> {
        let signer = ActiveSigner::Keys(Keys::generate());
        mirror_behind(signer, &format!("https://one.example/{HASH}"), &[server.to_string()], 2, &[])
    }

    #[tokio::test]
    async fn a_refused_copy_is_tried_again() {
        let _account = account();
        let (base, asked) = server(1).await;
        assert_eq!(send(&base), [format!("{base}{HASH}")], "named at once");
        settle(|| load().is_empty()).await;
        assert_eq!(asked.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_server_that_never_takes_it_stays_owed_and_is_no_longer_named() {
        let _account = account();
        let (base, asked) = server(usize::MAX).await;
        assert_eq!(send(&base).len(), 1);
        settle(|| !locked(&live().failing).is_empty()).await;
        assert_eq!(asked.load(Ordering::SeqCst), TRIES.len());
        assert_eq!(load().len(), 1);
        assert_eq!(send(&base), Vec::<String>::new());
    }

    #[tokio::test]
    async fn a_later_run_finishes_what_was_left() {
        let _account = account();
        let (base, asked) = server(0).await;
        crate::signer::set_test_signer(Some(ActiveSigner::Keys(Keys::generate())));
        let left = Owed {
            url: format!("https://one.example/{HASH}"),
            servers: vec![base],
            since: crate::clock::timestamp().as_secs(),
            runs: 0,
        };
        edit(|all| all.push(left));
        resume();
        settle(|| load().is_empty()).await;
        assert_eq!(asked.load(Ordering::SeqCst), 1);
        crate::signer::set_test_signer(None);
    }

    fn owed(url: &str) -> Owed {
        Owed { url: url.into(), servers: vec!["https://two.example/".into()], since: 1, runs: 0 }
    }

    #[test]
    fn what_is_owed_survives_until_the_file_is_deleted() {
        let _account = account();
        let url = format!("https://one.example/{HASH}.bin");
        let other = format!("https://one.example/{}", "1".repeat(64));
        edit(|all| all.extend([owed(&url), owed(&other)]));
        assert!(still_owed(&url) && still_owed(&other));

        // Any server's address for the same bytes names the same file.
        forget(&[format!("https://two.example/{HASH}")]);
        assert!(!still_owed(&url));
        assert!(still_owed(&other));
        forget(&[other.clone()]);
        assert_eq!(crate::db::settings::get_sql_setting(SETTING.to_string()).unwrap(), None);
    }

    #[test]
    fn copies_are_named_before_they_exist() {
        let named = crate::blossom::hash_swap_candidates(
            &format!("https://one.example/{HASH}.bin"),
            &["https://two.example/".into(), "https://one.example/".into()],
        );
        assert_eq!(named, [format!("https://two.example/{HASH}.bin")]);
        assert!(same_origin(&named[0], "https://two.example/"));
        assert!(!same_origin(&named[0], "https://three.example/"));
    }
}
