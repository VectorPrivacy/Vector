//! WebXDC Mini App helpers shared across transports (DM + Community).
//!
//! The realtime-channel topic for a Mini App is minted ONCE at send time and
//! carried on the file event as a `webxdc-topic` tag, so every participant
//! joins the SAME gossip topic. Locally-derived topics are asymmetric in DMs
//! (each side's chat_id is the other party's npub), which silently splits the
//! players onto disjoint topics — the tag is the single source of truth.

/// Mint a fresh realtime-channel topic id for an outbound `.xdc` attachment.
///
/// 32 bytes of SHA-256 over a domain separator + file hash + sender + send-time
/// nanos + a per-process counter, encoded base32 (RFC 4648, no padding) — the
/// same codec the miniapp realtime layer's `decode_topic_id` expects, so the tag
/// value round-trips into an iroh `TopicId`.
///
/// The counter is what actually guarantees re-sends are distinct sessions. The
/// clock cannot: `SystemTime::now()` reports nanos but does not RESOLVE them, so
/// two sends of the same file inside one tick hashed identical input and minted
/// the same topic — the "fresh" session silently rejoined the previous one.
pub fn mint_topic_id(file_hash: &str, sender_hex: &str) -> String {
    use sha2::{Digest, Sha256};
    use std::sync::atomic::{AtomicU64, Ordering};
    static MINTED: AtomicU64 = AtomicU64::new(0);
    // device-clock: entropy for an id, not a time anyone reads.
    let nanos = web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seq = MINTED.fetch_add(1, Ordering::Relaxed);
    let mut hasher = Sha256::new();
    hasher.update(b"webxdc-realtime-v1:");
    hasher.update(file_hash.as_bytes());
    hasher.update(b":");
    hasher.update(sender_hex.as_bytes());
    hasher.update(b":");
    hasher.update(nanos.to_le_bytes());
    hasher.update(b":");
    hasher.update(seq.to_le_bytes());
    base32_nopad_encode(&hasher.finalize())
}

/// Derive the realtime topic for a URL-shared Mini App.
///
/// A pasted `.xdc` URL has no file event to carry a minted topic, so every
/// recipient derives the same one from what the message already gives them:
/// the URL string and the message id (which keeps re-shares distinct
/// sessions, the role nanos+counter play in `mint_topic_id`). Deliberately
/// NOT the content hash: servers rebuild identical apps into new bytes, and
/// players who tapped the same card at different times must still share a
/// session — the message is the session anchor, the URL only the source.
pub fn derive_url_topic_id(url: &str, msg_id: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(b"webxdc-url-realtime-v1:");
    hasher.update(url.as_bytes());
    hasher.update(b":");
    hasher.update(msg_id.as_bytes());
    base32_nopad_encode(&hasher.finalize())
}

/// BASE32 no-pad decoding (RFC 4648), the inverse of [`base32_nopad_encode`].
pub fn base32_nopad_decode(encoded: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(encoded.len() * 5 / 8);
    let (mut buf, mut bits) = (0u64, 0u32);
    for &c in encoded {
        let v = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a',
            b'2'..=b'7' => c - b'2' + 26,
            _ => return Err(format!("invalid base32 character {:?}", c as char)),
        };
        buf = (buf << 5) | v as u64;
        bits += 5;
        if bits >= 8 {
            bits -= 8;
            out.push((buf >> bits) as u8);
        }
    }
    Ok(out)
}

/// BASE32 no-pad encoding (RFC 4648). Mirrors the miniapp realtime layer's
/// codec exactly — the two must agree for topic tags to decode.
pub fn base32_nopad_encode(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    let mut buf: u64 = 0;
    let mut bits: u32 = 0;
    for &b in bytes {
        buf = (buf << 8) | b as u64;
        bits += 8;
        while bits >= 5 {
            bits -= 5;
            out.push(ALPHABET[((buf >> bits) & 0x1F) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(ALPHABET[((buf << (5 - bits)) & 0x1F) as usize] as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minted_topic_is_32_bytes_base32() {
        let t = mint_topic_id("abc123", "deadbeef");
        // 32 bytes → ceil(256/5) = 52 base32 chars
        assert_eq!(t.len(), 52);
        assert!(t.chars().all(|c| c.is_ascii_uppercase() || ('2'..='7').contains(&c)));
    }

    #[test]
    fn resends_mint_distinct_topics() {
        let a = mint_topic_id("abc123", "deadbeef");
        let b = mint_topic_id("abc123", "deadbeef");
        assert_ne!(a, b, "same file re-sent must start a fresh session topic");
    }

    #[test]
    fn base32_matches_rfc4648_vectors() {
        // RFC 4648 §10 test vectors (padding stripped)
        assert_eq!(base32_nopad_encode(b""), "");
        assert_eq!(base32_nopad_encode(b"f"), "MY");
        assert_eq!(base32_nopad_encode(b"fo"), "MZXQ");
        assert_eq!(base32_nopad_encode(b"foo"), "MZXW6");
        assert_eq!(base32_nopad_encode(b"foob"), "MZXW6YQ");
        assert_eq!(base32_nopad_encode(b"fooba"), "MZXW6YTB");
        assert_eq!(base32_nopad_encode(b"foobar"), "MZXW6YTBOI");
    }
}

/// The kind-3310 peer-signal content on the Concord chat plane:
/// `{"op":"ad","topic":..,"addr":..}` advertises an Iroh node, `{"op":"left",..}`
/// departs.
pub fn peer_signal_content(topic_id: &str, node_addr: Option<&str>) -> String {
    match node_addr {
        Some(addr) => serde_json::json!({ "op": "ad", "topic": topic_id, "addr": addr }).to_string(),
        None => serde_json::json!({ "op": "left", "topic": topic_id }).to_string(),
    }
}

/// [`peer_signal_content`] for an advertisement that also names a voice party address.
pub fn peer_signal_content_voice(topic_id: &str, node_addr: &str, voice: &str) -> String {
    serde_json::json!({ "op": "ad", "topic": topic_id, "addr": node_addr, "voice": voice }).to_string()
}

/// The voice party address an advertisement carries, if any.
pub fn peer_signal_voice(content: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(content).ok()?;
    v.get("voice").and_then(|a| a.as_str()).filter(|a| !a.is_empty() && a.len() <= 1024).map(str::to_string)
}

/// Parse + bound a kind-3310 peer signal: `Some((topic, Some(addr)))` for an
/// advertisement, `Some((topic, None))` for a departure. Both fields are
/// author-controlled: the topic must be a 52-char base32 TopicId and the addr is
/// size-bounded — the realtime layer's decode is the final word.
pub fn parse_peer_signal(content: &str) -> Option<(String, Option<String>)> {
    let v: serde_json::Value = serde_json::from_str(content).ok()?;
    let topic_id = v
        .get("topic")
        .and_then(|t| t.as_str())
        .filter(|t| t.len() == 52 && t.bytes().all(|b| b.is_ascii_uppercase() || (b'2'..=b'7').contains(&b)))?
        .to_string();
    let node_addr = match v.get("op").and_then(|o| o.as_str())? {
        "ad" => Some(v.get("addr").and_then(|a| a.as_str()).filter(|a| !a.is_empty() && a.len() <= 2048)?.to_string()),
        "left" => None,
        _ => return None,
    };
    Some((topic_id, node_addr))
}

#[cfg(test)]
mod url_topic_tests {
    use super::*;

    #[test]
    fn a_url_topic_is_deterministic_per_message_and_survives_server_rebuilds() {
        let a = derive_url_topic_id("https://x.org/app.xdc", "msg1");
        assert_eq!(a, derive_url_topic_id("https://x.org/app.xdc", "msg1"));
        assert_eq!(a.len(), 52, "must be a valid 52-char base32 TopicId");
        assert!(parse_peer_signal(&peer_signal_content(&a, Some("iroh:x"))).is_some());
        assert_ne!(a, derive_url_topic_id("https://x.org/other.xdc", "msg1"), "different URL = disjoint topics");
        assert_ne!(a, derive_url_topic_id("https://x.org/app.xdc", "msg2"), "re-share = fresh session");
    }
}

#[cfg(test)]
mod peer_signal_tests {
    use super::*;

    #[test]
    fn peer_signal_round_trips_and_bounds() {
        let topic = "A".repeat(52);
        let ad = peer_signal_content(&topic, Some("iroh:node/abc"));
        assert_eq!(parse_peer_signal(&ad), Some((topic.clone(), Some("iroh:node/abc".into()))));
        let left = peer_signal_content(&topic, None);
        assert_eq!(parse_peer_signal(&left), Some((topic.clone(), None)));

        // Author-controlled fields are bounded: bad topic, oversized addr, junk op.
        assert_eq!(parse_peer_signal(&peer_signal_content("short", Some("a"))), None);
        let oversized = "a".repeat(2049);
        assert_eq!(parse_peer_signal(&peer_signal_content(&topic, Some(&oversized))), None);
        assert_eq!(parse_peer_signal(&format!("{{\"op\":\"warp\",\"topic\":\"{topic}\"}}")), None);
        assert_eq!(parse_peer_signal("not json"), None);
    }
}

/// Represents a Mini App listing in the marketplace
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct MarketplaceApp {
    /// Unique identifier (from d-tag)
    pub id: String,
    /// Display name
    pub name: String,
    /// Description
    pub description: String,
    /// Version string
    pub version: String,
    /// Blossom SHA-256 hash of the .xdc file
    pub blossom_hash: String,
    /// Full Blossom download URL
    pub download_url: String,
    /// File size in bytes
    pub size: u64,
    /// Optional icon URL (Blossom)
    pub icon_url: Option<String>,
    /// Optional icon MIME type (e.g., "image/png", "image/svg+xml")
    pub icon_mime: Option<String>,
    /// Locally cached icon path (for offline support)
    pub icon_cached: Option<String>,
    /// Categories/tags
    pub categories: Vec<String>,
    /// Extended description or changelog (from content)
    pub changelog: Option<String>,
    /// Developer name (the actual creator of the game/app)
    pub developer: Option<String>,
    /// Source code or website URL
    pub source_url: Option<String>,
    /// Publisher's public key (npub)
    pub publisher: String,
    /// When it was released: the event's time, or the date an edit of it carries
    pub published_at: u64,
    /// When this copy was signed: of an app's copies, the newest is the app
    pub signed_at: u64,
    /// Whether this app is installed locally
    pub installed: bool,
    /// Local file path if installed
    pub local_path: Option<String>,
    /// Installed version (if different from marketplace version, update is available)
    pub installed_version: Option<String>,
    /// Whether an update is available (marketplace version != installed version)
    pub update_available: bool,
    /// Requested permissions (comma-separated string for easy serialization)
    /// Format: "microphone,camera,fullscreen"
    pub requested_permissions: String,
    /// The publisher took it out of the store. Kept so installed and shared copies still resolve.
    pub delisted: bool,
}

impl MarketplaceApp {
    /// Whether it belongs in a list of apps: a delisted one only where it's installed.
    pub fn listed(&self) -> bool {
        !self.delisted || self.installed || self.local_path.is_some()
    }

    /// A delisting carries little of the listing: keep what was held of it.
    pub fn over(self, held: &MarketplaceApp) -> MarketplaceApp {
        if !self.delisted || held.publisher != self.publisher {
            return self;
        }
        MarketplaceApp { delisted: true, signed_at: self.signed_at, update_available: false, ..held.clone() }
    }
}

// ─── Marketplace listings (kind 30078, `t=miniapp`) ─────────────────────────

use nostr_sdk::prelude::*;

/// The event kind for Mini App marketplace listings
/// Kind 30078 = Parameterized Replaceable Application-Specific Data
pub const MINIAPP_MARKETPLACE_KIND: u16 = 30078;

/// The application identifier for Vector Mini Apps marketplace
pub const MINIAPP_APP_ID: &str = "vector/miniapp";

/// Trusted publisher npub (only apps from this pubkey are shown initially)
/// This is the Vector project's official npub for publishing verified apps
pub const TRUSTED_PUBLISHER: &str = "npub16ye7evyevwnl0fc9hujsxf9zym72e063awn0pvde0huvpyec5nyq4dg4wn";

/// Parse a Nostr event into a MarketplaceApp
/// A marketplace `d`-tag id is attacker-controlled and becomes a filesystem path (`<id>.xdc`).
/// Allow only a bounded, separator-free, traversal-free token so an id can never escape the
/// miniapps dir. Permits reverse-DNS / slug / hash ids; bans `/`, `\`, `..`, absolute/UNC paths.
pub fn is_safe_app_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 128
        && !id.contains("..")
        && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

pub fn parse_marketplace_event(event: &Event) -> Option<MarketplaceApp> {
    // Verify it's the correct kind
    if event.kind.as_u16() != MINIAPP_MARKETPLACE_KIND {
        return None;
    }

    // Extract required tags
    let mut id = None;
    let mut name = None;
    let mut description = None;
    let mut version = None;
    let mut blossom_hash = None;
    let mut download_url = None;
    let mut size: Option<u64> = None;
    let mut icon_url = None;
    let mut icon_mime = None;
    let mut categories = Vec::new();
    let mut developer = None;
    let mut source_url = None;
    let mut requested_permissions = String::new();
    let mut released_at: Option<u64> = None;
    let mut delisted = false;

    for tag in event.tags.iter() {
        let tag_vec: Vec<String> = tag.clone().to_vec();
        if tag_vec.first().is_some_and(|t| t == "deleted") {
            delisted = true;
        }
        if tag_vec.len() < 2 {
            continue;
        }

        match tag_vec[0].as_str() {
            "d" => id = Some(tag_vec[1].clone()),
            "name" => name = Some(tag_vec[1].clone()),
            "description" => description = Some(tag_vec[1].clone()),
            "version" => version = Some(tag_vec[1].clone()),
            "x" => blossom_hash = Some(tag_vec[1].clone()),
            "url" => download_url = Some(tag_vec[1].clone()),
            "size" => size = tag_vec[1].parse().ok(),
            "icon" => {
                // Icon tag format: ["icon", "<url>", "<mime-type>"]
                icon_url = Some(tag_vec[1].clone());
                if tag_vec.len() >= 3 {
                    icon_mime = Some(tag_vec[2].clone());
                }
            }
            "dev" => developer = Some(tag_vec[1].clone()),
            "src" => source_url = Some(tag_vec[1].clone()),
            "permissions" => {
                // Permissions tag format: ["permissions", "microphone,camera,fullscreen"]
                requested_permissions = tag_vec[1].clone();
            }
            "published_at" => released_at = tag_vec[1].parse().ok(),
            "t" => {
                // Skip the generic "miniapp" and "webxdc" tags for categories
                let tag_value = &tag_vec[1];
                if tag_value != "miniapp" && tag_value != "webxdc" {
                    categories.push(tag_value.clone());
                }
            }
            _ => {}
        }
    }

    // Validate required fields
    let id = id?;
    if !is_safe_app_id(&id) {
        log_warn!("[Marketplace] Rejected app with unsafe d-tag id: {:?}", id);
        return None;
    }
    let name = name?;
    // A delisting names no download, which is also what keeps older clients from listing it.
    let download_url = if delisted { String::new() } else { download_url? };
    let blossom_hash = if delisted { blossom_hash.unwrap_or_default() } else { blossom_hash? };

    let publisher = event.pubkey.to_bech32().unwrap_or_else(|_| event.pubkey.to_hex());
    // An edited listing keeps the release date it carries; one claimed after the event itself isn't believed.
    let created = event.created_at.as_secs();
    let published_at = released_at.filter(|t| *t <= created).unwrap_or(created);

    Some(MarketplaceApp {
        id,
        name,
        description: description.unwrap_or_default(),
        version: version.unwrap_or_else(|| "1.0.0".to_string()),
        blossom_hash,
        download_url,
        size: size.unwrap_or(0),
        icon_url,
        icon_mime,
        icon_cached: None,
        categories,
        changelog: if event.content.is_empty() { None } else { Some(event.content.clone()) },
        developer,
        source_url,
        publisher,
        published_at,
        signed_at: created,
        installed: false,
        local_path: None,
        installed_version: None,
        update_available: false,
        requested_permissions,
        delisted,
    })
}

/// One app's listing as the relays hold it now; None when none of them answers with it. Bounded,
/// so an install offline or behind a silent relay goes on with the listing it already has.
pub async fn newest_listing(client: &Client, app_id: &str) -> Option<MarketplaceApp> {
    let filter = Filter::new()
        .kind(Kind::from(MINIAPP_MARKETPLACE_KIND))
        .author(PublicKey::from_bech32(TRUSTED_PUBLISHER).ok()?)
        .identifier(app_id);
    listing_from(client, filter, crate::relay_request_timeout(std::time::Duration::from_secs(4))).await
}

async fn listing_from(client: &Client, filter: Filter, wait: std::time::Duration) -> Option<MarketplaceApp> {
    let fetch = async { client.fetch_events(filter).timeout(wait).await };
    let events = crate::rt::time::timeout(wait + std::time::Duration::from_secs(1), fetch).await.ok()?.ok()?;
    events.iter().filter_map(parse_marketplace_event).max_by_key(|app| app.signed_at)
}

/// The publisher-supplied metadata of a marketplace listing.
pub struct MarketplaceListing<'a> {
    pub app_id: &'a str,
    pub name: &'a str,
    pub description: &'a str,
    pub version: &'a str,
    pub categories: Vec<&'a str>,
    pub changelog: Option<&'a str>,
    pub developer: Option<&'a str>,
    pub source_url: Option<&'a str>,
    /// Comma-separated permissions string
    pub permissions: Option<&'a str>,
    /// The release date an edit keeps (`published_at` tag); None for a new release, dated by the event.
    pub released_at: Option<u64>,
}

/// Build a Nostr event for publishing a Mini App to the marketplace
pub async fn build_marketplace_event<T: crate::signer::VectorSigner>(
    signer: &T,
    listing: &MarketplaceListing<'_>,
    blossom_hash: &str,
    download_url: &str,
    size: u64,
    icon_info: Option<(&str, &str)>, // (url, mime_type)
) -> Result<Event, String> {
    let tags = marketplace_tags(listing, blossom_hash, download_url, size, icon_info);
    EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), listing.changelog.unwrap_or(""))
        .tags(tags)
        .finalize_async(signer)
        .await
        .map_err(|e| format!("Failed to sign marketplace event: {}", e))
}

/// A listing's tags; an icon without a known MIME type is written without one.
fn marketplace_tags(
    listing: &MarketplaceListing<'_>,
    blossom_hash: &str,
    download_url: &str,
    size: u64,
    icon_info: Option<(&str, &str)>,
) -> Vec<Tag> {
    let MarketplaceListing {
        app_id,
        name,
        description,
        version,
        ref categories,
        developer,
        source_url,
        permissions,
        released_at,
        changelog: _,
    } = *listing;
    let mut tags = vec![
        Tag::custom("d", vec![app_id.to_string()]),
        Tag::custom("name", vec![name.to_string()]),
        Tag::custom("description", vec![description.to_string()]),
        Tag::custom("version", vec![version.to_string()]),
        Tag::custom("x", vec![blossom_hash.to_string()]),
        Tag::custom("url", vec![download_url.to_string()]),
        Tag::custom("size", vec![size.to_string()]),
        Tag::custom("t", vec!["miniapp".to_string()]),
        Tag::custom("t", vec!["webxdc".to_string()]),
    ];

    // Add optional icon with MIME type: ["icon", "<url>", "<mime-type>"]
    if let Some((icon_url, mime_type)) = icon_info {
        let mut icon = vec![icon_url.to_string()];
        if !mime_type.is_empty() {
            icon.push(mime_type.to_string());
        }
        tags.push(Tag::custom("icon", icon));
    }

    if let Some(at) = released_at {
        tags.push(Tag::custom("published_at", vec![at.to_string()]));
    }

    // Add optional developer name
    if let Some(dev) = developer {
        if !dev.is_empty() {
            tags.push(Tag::custom(
                "dev",
                vec![dev.to_string()]
            ));
        }
    }

    // Add optional source URL
    if let Some(src) = source_url {
        if !src.is_empty() {
            tags.push(Tag::custom(
                "src",
                vec![src.to_string()]
            ));
        }
    }

    // Add category tags
    for category in categories {
        tags.push(Tag::custom("t", vec![category.to_string()]));
    }

    // Add optional permissions tag
    if let Some(perms) = permissions {
        if !perms.is_empty() {
            tags.push(Tag::custom(
                "permissions",
                vec![perms.to_string()]
            ));
        }
    }

    tags
}

/// Re-sign a listing's metadata over the package it already names: its text, tags and
/// permissions change, its download and release date don't. Only its publisher can, as
/// the replacement is keyed by their pubkey. The version stays the package's.
pub async fn edit_marketplace_listing(
    current: &MarketplaceApp,
    listing: &MarketplaceListing<'_>,
) -> Result<MarketplaceApp, String> {
    if listing.app_id != current.id {
        return Err("A listing keeps its App ID".into());
    }
    let me = crate::state::my_public_key().ok_or("Not signed in")?;
    if PublicKey::parse(&current.publisher).ok() != Some(me) {
        return Err("Only its publisher can edit this listing".into());
    }
    let signer = crate::signer::active_signer()?;
    let listing = MarketplaceListing {
        version: &current.version,
        categories: listing.categories.clone(),
        released_at: Some(current.published_at),
        ..*listing
    };
    let icon = current.icon_url.as_deref().map(|url| (url, current.icon_mime.as_deref().unwrap_or("")));
    let event = build_marketplace_event(&signer, &listing, &current.blossom_hash, &current.download_url, current.size, icon).await?;
    let client = crate::state::nostr_client().ok_or("Not connected")?;
    crate::inbox_relays::send_event_pool_first_ok(&client, &event)
        .await
        .map_err(|e| format!("Failed to publish the listing: {e}"))?;
    let mut app = parse_marketplace_event(&event).ok_or("The edited listing didn't parse")?;
    app.icon_cached = current.icon_cached.clone();
    app.installed = current.installed;
    app.local_path = current.local_path.clone();
    app.installed_version = current.installed_version.clone();
    app.update_available = current.update_available;
    Ok(app)
}

/// The listing's replacement once delisted: same address, so relays drop the listing for it.
/// The hash and permissions stay, for copies already installed or shared.
fn delisting_event(current: &MarketplaceApp, at: u64) -> EventBuilder {
    let mut tags = vec![
        Tag::custom("d", vec![current.id.clone()]),
        Tag::custom("name", vec![current.name.clone()]),
        Tag::custom("x", vec![current.blossom_hash.clone()]),
        Tag::custom("t", vec!["miniapp".to_string()]),
        Tag::custom("deleted", Vec::<String>::new()),
    ];
    if !current.requested_permissions.is_empty() {
        tags.push(Tag::custom("permissions", vec![current.requested_permissions.clone()]));
    }
    EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), "")
        .tags(tags)
        .custom_created_at(Timestamp::from(at))
}

/// The NIP-09 request for the listing's address, covering every version signed up to `at`.
fn delisting_request(publisher: PublicKey, app_id: &str, at: u64) -> EventBuilder {
    let address = format!("{MINIAPP_MARKETPLACE_KIND}:{}:{app_id}", publisher.to_hex());
    EventBuilder::new(Kind::EventDeletion, "")
        .tags([Tag::custom("a", vec![address]), Tag::custom("k", vec![MINIAPP_MARKETPLACE_KIND.to_string()])])
        .custom_created_at(Timestamp::from(at))
}

/// Take a listing out of the store: a replacement that lists nothing, then a deletion request
/// for the versions before it. Only its publisher can. Publishing the App ID again relists it.
pub async fn delist_marketplace_app(current: &MarketplaceApp) -> Result<MarketplaceApp, String> {
    let me = crate::state::my_public_key().ok_or("Not signed in")?;
    if PublicKey::parse(&current.publisher).ok() != Some(me) {
        return Err("Only its publisher can delist this app".into());
    }
    let signer = crate::signer::active_signer()?;
    let client = crate::state::nostr_client().ok_or("Not connected")?;
    // Past the listing's own time even if this clock is behind the one that signed it.
    let at = crate::clock::now_secs().max(current.signed_at);
    let replacement = delisting_event(current, at + 1)
        .finalize_async(&signer)
        .await
        .map_err(|e| format!("Failed to sign the delisting: {e}"))?;
    let request = delisting_request(me, &current.id, at)
        .finalize_async(&signer)
        .await
        .map_err(|e| format!("Failed to sign the deletion request: {e}"))?;
    let sent = crate::inbox_relays::send_event_pool_first_ok(&client, &replacement)
        .await
        .map_err(|e| format!("Failed to publish the delisting: {e}"))?;
    if sent.success.is_empty() {
        return Err("No relay accepted the delisting".into());
    }
    // The replacement already delists it, so a relay refusing deletions costs nothing.
    if let Err(e) = crate::inbox_relays::send_event_pool_first_ok(&client, &request).await {
        log_warn!("[Marketplace] Deletion request not sent: {e}");
    }
    Ok(parse_marketplace_event(&replacement).ok_or("The delisting didn't parse")?.over(current))
}

#[cfg(test)]
mod delisting_tests {
    use super::*;

    fn held(publisher: &Keys) -> MarketplaceApp {
        MarketplaceApp {
            id: "app".into(),
            name: "App".into(),
            description: "Words".into(),
            blossom_hash: "ab".repeat(32),
            download_url: "https://example.com/x".into(),
            publisher: publisher.public_key().to_bech32().unwrap(),
            requested_permissions: "microphone".into(),
            published_at: 1_000,
            signed_at: 2_000,
            installed: true,
            update_available: true,
            ..Default::default()
        }
    }

    #[test]
    fn a_delisting_reads_as_one_and_keeps_what_copies_need() {
        let keys = Keys::generate();
        let current = held(&keys);
        let event = delisting_event(&current, 3_000).finalize(&keys).unwrap();
        let app = parse_marketplace_event(&event).unwrap();
        assert!(app.delisted && !app.listed());
        assert_eq!((app.signed_at, app.download_url.as_str()), (3_000, ""));
        assert_eq!((app.blossom_hash.as_str(), app.requested_permissions.as_str()), (current.blossom_hash.as_str(), "microphone"));
        assert!(event.tags.iter().all(|t| t.as_slice()[0] != "url"), "older clients need a url to list it");

        let merged = app.over(&current);
        assert!(merged.delisted && merged.listed() && !merged.update_available, "installed copies stay listed, with no update");
        assert_eq!((merged.description.as_str(), merged.published_at, merged.signed_at), ("Words", 1_000, 3_000));
    }

    #[test]
    fn another_publisher_cannot_take_over_a_held_listing() {
        let current = held(&Keys::generate());
        let other = delisting_event(&current, 3_000).finalize(&Keys::generate()).unwrap();
        let app = parse_marketplace_event(&other).unwrap().over(&current);
        assert!(app.description.is_empty());
    }

    #[test]
    fn the_deletion_request_names_the_listing_address() {
        let keys = Keys::generate();
        let event = delisting_request(keys.public_key(), "app", 3_000).finalize(&keys).unwrap();
        assert_eq!(event.kind, Kind::EventDeletion);
        let a = event.tags.iter().map(|t| t.as_slice()).find(|t| t[0] == "a").unwrap();
        assert_eq!(a[1], format!("30078:{}:app", keys.public_key().to_hex()));
    }

    #[test]
    fn a_listing_without_a_download_is_still_refused() {
        let event = EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), "")
            .tags([Tag::custom("d", vec!["app".to_string()]), Tag::custom("name", vec!["App".to_string()])])
            .finalize(&Keys::generate())
            .unwrap();
        assert!(parse_marketplace_event(&event).is_none());
    }
}

#[cfg(test)]
mod listing_date_tests {
    use super::*;

    fn listing(created: u64, released: Option<&str>) -> Event {
        let mut tags = vec![
            Tag::custom("d", vec!["app".to_string()]),
            Tag::custom("name", vec!["App".to_string()]),
            Tag::custom("x", vec!["ab".repeat(32)]),
            Tag::custom("url", vec!["https://example.com/x".to_string()]),
        ];
        if let Some(at) = released {
            tags.push(Tag::custom("published_at", vec![at.to_string()]));
        }
        EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), "")
            .tags(tags)
            .custom_created_at(Timestamp::from(created))
            .finalize(&Keys::generate())
            .unwrap()
    }

    #[test]
    fn an_edit_keeps_its_release_date() {
        assert_eq!(parse_marketplace_event(&listing(2_000, Some("1000"))).unwrap().published_at, 1_000);
    }

    #[test]
    fn an_edit_names_the_same_package_and_keeps_its_date() {
        let listing = MarketplaceListing {
            app_id: "app", name: "App", description: "New words", version: "1.2.0",
            categories: vec!["game", "mobile"], changelog: Some("Fixes"), developer: None,
            source_url: None, permissions: None, released_at: Some(1_000),
        };
        let hash = "cd".repeat(32);
        let tags = marketplace_tags(&listing, &hash, "https://example.com/pkg", 42, Some(("https://example.com/i.png", "")));
        let event = EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), "Fixes")
            .tags(tags)
            .custom_created_at(Timestamp::from(5_000))
            .finalize(&Keys::generate())
            .unwrap();
        let app = parse_marketplace_event(&event).unwrap();
        assert_eq!((app.blossom_hash.as_str(), app.download_url.as_str(), app.size), (hash.as_str(), "https://example.com/pkg", 42));
        assert_eq!((app.published_at, app.signed_at), (1_000, 5_000));
        assert_eq!(app.categories, vec!["game", "mobile"]);
        assert_eq!(app.icon_url.as_deref(), Some("https://example.com/i.png"));
        assert_eq!(app.icon_mime, None, "no MIME type is written as none, not as empty");
    }

    #[test]
    fn a_release_is_dated_by_its_event() {
        assert_eq!(parse_marketplace_event(&listing(2_000, None)).unwrap().published_at, 2_000);
        // A release date after the event, or one that isn't a number, isn't believed.
        assert_eq!(parse_marketplace_event(&listing(2_000, Some("3000"))).unwrap().published_at, 2_000);
        assert_eq!(parse_marketplace_event(&listing(2_000, Some("soon"))).unwrap().published_at, 2_000);
    }
}

#[cfg(test)]
mod app_id_tests {
    use super::is_safe_app_id;

    #[test]
    fn accepts_normal_ids() {
        for id in ["com.example.app", "my-cool-app", "abc123", "app.v2", "a"] {
            assert!(is_safe_app_id(id), "should accept {:?}", id);
        }
        assert!(is_safe_app_id(&"x".repeat(128)), "128 chars should be accepted");
    }

    #[test]
    fn rejects_traversal_and_unsafe() {
        for id in ["", "..", "....", "a..b", "../../etc/passwd", "..\\win",
                   "foo/bar", "foo\\bar", "/abs", "C:\\x", "app id", "café"] {
            assert!(!is_safe_app_id(id), "should reject {:?}", id);
        }
        assert!(!is_safe_app_id(&"x".repeat(129)), "129 chars should be rejected");
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod newest_listing_tests {
    use super::*;
    use std::time::Duration;

    async fn client_for(url: &str) -> Client {
        let client = crate::nostr_client_builder().build();
        client.add_relay(url).await.unwrap();
        client.connect().await;
        client
    }

    async fn publish(client: &Client, keys: &Keys, version: &str, at: u64) {
        let listing = MarketplaceListing {
            app_id: "game",
            name: "Game",
            description: "",
            version,
            categories: Vec::new(),
            changelog: None,
            developer: None,
            source_url: None,
            permissions: None,
            released_at: None,
        };
        let event = EventBuilder::new(Kind::from(MINIAPP_MARKETPLACE_KIND), "")
            .tags(marketplace_tags(&listing, "ab", "https://example.com/game.xdc", 1, None))
            .custom_created_at(Timestamp::from_secs(at))
            .finalize(keys)
            .unwrap();
        client.send_event(&event).await.unwrap();
    }

    fn game(keys: &Keys) -> Filter {
        Filter::new().kind(Kind::from(MINIAPP_MARKETPLACE_KIND)).author(keys.public_key()).identifier("game")
    }

    #[tokio::test]
    async fn a_republished_app_reads_as_its_newest_listing() {
        let relay = nostr_sdk::local_relay::LocalRelay::builder().build();
        relay.run().await.unwrap();
        let client = client_for(&relay.url().await.to_string()).await;
        let keys = Keys::generate();
        publish(&client, &keys, "1.0.0", 1_000).await;
        publish(&client, &keys, "1.0.1", 2_000).await;

        let newest = listing_from(&client, game(&keys), Duration::from_secs(5)).await.unwrap();
        assert_eq!(newest.version, "1.0.1");
    }

    #[tokio::test]
    async fn an_unreachable_or_silent_relay_gives_up_in_time() {
        let keys = Keys::generate();
        // Accepts the connection and never says a word.
        let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let silent_url = format!("ws://{}", silent.local_addr().unwrap());
        for url in ["ws://127.0.0.1:1".to_string(), silent_url] {
            let client = client_for(&url).await;
            let started = web_time::Instant::now();
            assert!(listing_from(&client, game(&keys), Duration::from_secs(1)).await.is_none());
            assert!(started.elapsed() < Duration::from_secs(3), "{url} held the install up");
        }
    }
}
