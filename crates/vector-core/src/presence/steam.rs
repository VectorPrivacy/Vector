//! Steam, read from the client's own files: the game it is running, the games installed and the
//! account signed in. No Steam API, SDK or key; nothing here touches the network.
//!
//! A status carries only the AppID (and, when the player opts in, their SteamID64). Viewers build
//! every link and fetch every picture from those numbers themselves.

use std::path::{Path, PathBuf};

/// The game id an activity is filed under, for the per-game privacy list: synced, so it must be
/// the same on every device.
pub fn game_id(app: u32) -> String {
    format!("steam:{app}")
}

/// AppIDs are allocated upward from 10 and stay well under this.
pub const MAX_APP: u32 = 99_999_999;

pub fn app_ok(app: u32) -> bool {
    (1..=MAX_APP).contains(&app)
}

/// SteamID64 of an individual account: 765611979… plus the 32-bit account id.
const INDIVIDUAL_BASE: u64 = 76_561_197_960_265_728;

pub fn sid_of_account(account: u32) -> Option<String> {
    (account != 0).then(|| (INDIVIDUAL_BASE + account as u64).to_string())
}

/// A SteamID64 as text, checked: 17 digits naming an individual account.
pub fn sid_ok(s: &str) -> Option<String> {
    if s.len() != 17 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let n: u64 = s.parse().ok()?;
    let account = n.checked_sub(INDIVIDUAL_BASE)?;
    (account > 0 && account <= u32::MAX as u64).then(|| s.to_string())
}

/// The store page, for viewers without Steam.
pub fn store_url(app: u32) -> String {
    format!("https://store.steampowered.com/app/{app}/")
}

/// The store page inside the Steam client.
pub fn store_uri(app: u32) -> String {
    format!("steam://store/{app}")
}

/// Runs the game (Steam installs it first when needed).
pub fn run_uri(app: u32) -> String {
    format!("steam://rungameid/{app}")
}

/// A player's profile inside the Steam client, where Steam's own Join button lives for friends.
pub fn profile_uri(sid: &str) -> Option<String> {
    sid_ok(sid).map(|s| format!("steam://url/SteamIDPage/{s}"))
}

/// A player's public profile page, which opens in Steam where it is installed.
pub fn profile_url(sid: &str) -> Option<String> {
    sid_ok(sid).map(|s| format!("https://steamcommunity.com/profiles/{s}"))
}

/// Steam's keyless store lookup for a batch of AppIDs: names, types and picture paths.
pub fn items_url(apps: &[u32]) -> String {
    let ids: Vec<String> = apps.iter().map(|a| format!("{{\"appid\":{a}}}")).collect();
    let input = format!(
        "{{\"ids\":[{}],\"context\":{{\"language\":\"english\",\"country_code\":\"US\"}},\"data_request\":{{\"include_assets\":true}}}}",
        ids.join(",")
    );
    let enc: String = url::form_urlencoded::byte_serialize(input.as_bytes()).collect();
    format!("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/?input_json={enc}")
}

/// The most AppIDs one lookup carries.
pub const ITEMS_BATCH: usize = 50;

/// A game's 32 px community icon, by the hash the store lookup names.
pub fn icon_url(app: u32, hash: &str) -> Option<String> {
    (hash.len() == 40 && hash.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/{app}/{}.jpg", hash.to_ascii_lowercase()))
}

/// A store picture by the relative path the lookup gives (`<hash>/header.jpg`).
pub fn asset_url(app: u32, path: &str) -> Option<String> {
    let ok = !path.is_empty()
        && path.len() <= 96
        && !path.contains("..")
        && !path.starts_with('/')
        && path.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'/' | b'.' | b'_' | b'-'))
        && (path.ends_with(".jpg") || path.ends_with(".png"));
    ok.then(|| format!("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/{app}/{path}"))
}

/// Only Steam's own picture hosts are ever fetched for a Steam game.
pub fn art_ok(url: &str) -> bool {
    ["https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/", "https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/"]
        .iter()
        .any(|p| url.starts_with(p))
        && !url.contains("..")
        && !url.contains('?')
        && !url.contains('#')
}

/// What Steam's store says about a game, parsed from one item of a GetItems answer.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct StoreInfo {
    pub app: u32,
    pub name: String,
    /// The 32 px icon's URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// 460x215.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub header: Option<String>,
    /// 600x900.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub portrait: Option<String>,
    /// The store's app type: 0 game, 1 demo, 2 mod, 6 software, 11 music…
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<u8>,
}

impl StoreInfo {
    /// Whether a library lists it among games: soundtracks and software stay out.
    pub fn is_game(&self) -> bool {
        self.kind.is_none_or(|k| matches!(k, 0..=2))
    }
}

/// Parses a GetItems answer. Items Steam doesn't know (`success` not 1) are left out.
pub fn parse_items(v: &serde_json::Value) -> Vec<StoreInfo> {
    let Some(items) = v.pointer("/response/store_items").and_then(|i| i.as_array()) else { return Vec::new() };
    items
        .iter()
        .filter(|i| i.get("success").and_then(|s| s.as_i64()) == Some(1))
        .filter_map(|i| {
            let app = i.get("appid").or_else(|| i.get("id")).and_then(|a| a.as_u64()).and_then(|a| u32::try_from(a).ok()).filter(|&a| app_ok(a))?;
            let name = super::wire::clean(i.get("name")?.as_str()?, 64);
            if name.is_empty() {
                return None;
            }
            let assets = i.get("assets");
            let asset = |k: &str| assets.and_then(|a| a.get(k)).and_then(|p| p.as_str()).and_then(|p| asset_url(app, p));
            Some(StoreInfo {
                app,
                name,
                icon: assets.and_then(|a| a.get("community_icon")).and_then(|h| h.as_str()).and_then(|h| icon_url(app, h)),
                header: asset("header"),
                portrait: asset("library_capsule"),
                kind: i.get("type").and_then(|t| t.as_u64()).and_then(|t| u8::try_from(t).ok()),
            })
        })
        .collect()
}

// ---------------------------------------------------------------------------------------------
// VDF (Valve's KeyValues text format)
// ---------------------------------------------------------------------------------------------

/// A KeyValues node: a string, or a block of keyed children in file order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Vdf {
    Str(String),
    Block(Vec<(String, Vdf)>),
}

impl Vdf {
    /// A child by key, case-insensitively, as Steam reads its own files.
    pub fn get(&self, key: &str) -> Option<&Vdf> {
        match self {
            Vdf::Block(kids) => kids.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).map(|(_, v)| v),
            Vdf::Str(_) => None,
        }
    }

    pub fn path(&self, keys: &[&str]) -> Option<&Vdf> {
        keys.iter().try_fold(self, |node, k| node.get(k))
    }

    pub fn str(&self) -> Option<&str> {
        match self {
            Vdf::Str(s) => Some(s),
            Vdf::Block(_) => None,
        }
    }

    pub fn str_at(&self, keys: &[&str]) -> Option<&str> {
        self.path(keys)?.str()
    }

    pub fn children(&self) -> &[(String, Vdf)] {
        match self {
            Vdf::Block(kids) => kids,
            Vdf::Str(_) => &[],
        }
    }
}

/// Parses a KeyValues text file into one root block. Malformed tails end the parse rather than
/// fail it: Steam rewrites these files while we read them.
pub fn parse_vdf(text: &str) -> Vdf {
    let mut toks = Tokens { b: text.as_bytes(), i: 0 };
    Vdf::Block(block(&mut toks, 0))
}

/// Nesting deeper than this is not a Steam file.
const MAX_DEPTH: usize = 32;

fn block(t: &mut Tokens, depth: usize) -> Vec<(String, Vdf)> {
    let mut out = Vec::new();
    while let Some(tok) = t.next() {
        let key = match tok {
            Tok::Close => break,
            Tok::Open => continue,
            Tok::Word(k) => k,
        };
        match t.next() {
            Some(Tok::Word(v)) => out.push((key, Vdf::Str(v))),
            Some(Tok::Open) if depth < MAX_DEPTH => out.push((key, Vdf::Block(block(t, depth + 1)))),
            _ => break,
        }
    }
    out
}

enum Tok {
    Open,
    Close,
    Word(String),
}

struct Tokens<'a> {
    b: &'a [u8],
    i: usize,
}

impl Tokens<'_> {
    fn next(&mut self) -> Option<Tok> {
        loop {
            let c = *self.b.get(self.i)?;
            match c {
                b' ' | b'\t' | b'\r' | b'\n' => self.i += 1,
                b'/' if self.b.get(self.i + 1) == Some(&b'/') => {
                    while self.b.get(self.i).is_some_and(|&c| c != b'\n') {
                        self.i += 1;
                    }
                }
                b'{' => {
                    self.i += 1;
                    return Some(Tok::Open);
                }
                b'}' => {
                    self.i += 1;
                    return Some(Tok::Close);
                }
                b'"' => {
                    self.i += 1;
                    let mut s = Vec::new();
                    while let Some(&c) = self.b.get(self.i) {
                        self.i += 1;
                        match c {
                            b'"' => return Some(Tok::Word(String::from_utf8_lossy(&s).into_owned())),
                            b'\\' => {
                                let e = *self.b.get(self.i)?;
                                self.i += 1;
                                s.push(match e {
                                    b'n' => b'\n',
                                    b't' => b'\t',
                                    other => other,
                                });
                            }
                            _ => s.push(c),
                        }
                    }
                    return None;
                }
                // A bare token, or a `[$WIN32]` conditional, runs to the next space or brace.
                _ => {
                    let start = self.i;
                    while self.b.get(self.i).is_some_and(|c| !matches!(c, b' ' | b'\t' | b'\r' | b'\n' | b'{' | b'}' | b'"')) {
                        self.i += 1;
                    }
                    let word = String::from_utf8_lossy(&self.b[start..self.i]).into_owned();
                    if word.starts_with('[') {
                        continue;
                    }
                    return Some(Tok::Word(word));
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------------------------
// The client's files
// ---------------------------------------------------------------------------------------------

/// Steam's data folder on this machine, if Steam is installed. Windows asks the registry
/// (`HKCU\Software\Valve\Steam\SteamPath`), so its caller passes that in to [`Steam::at`].
#[cfg(not(any(target_os = "windows", target_family = "wasm", target_os = "android")))]
pub fn find_root() -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let candidates: &[&str] = if cfg!(target_os = "macos") {
        &["Library/Application Support/Steam"]
    } else {
        &[".steam/steam", ".local/share/Steam", ".var/app/com.valvesoftware.Steam/.local/share/Steam", ".steam/debian-installation"]
    };
    candidates.iter().map(|c| home.join(c)).find(|p| p.join("steamapps").is_dir() || p.join("config").is_dir())
}

/// Where `registry.vdf` lives: beside the data folder on macOS, in `~/.steam` on Linux.
#[cfg(not(any(target_os = "windows", target_family = "wasm", target_os = "android")))]
pub fn registry_file(root: &Path) -> Option<PathBuf> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let candidates = [
        root.join("registry.vdf"),
        home.join(".steam/registry.vdf"),
        home.join(".var/app/com.valvesoftware.Steam/.steam/registry.vdf"),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

/// What `registry.vdf` (or the Windows registry) says right now.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Running {
    /// The AppID Steam launched, when a game is up.
    pub app: Option<u32>,
    /// The signed-in account, as a 32-bit account id.
    pub account: Option<u32>,
}

/// Reads `registry.vdf`'s text. Steam's keys sit under `Registry/HKCU/Software/Valve/Steam`;
/// apps marked `Running` count when `RunningAppID` hasn't been written (macOS writes late).
pub fn running_from_registry(text: &str) -> Running {
    let root = parse_vdf(text);
    let Some(steam) = root.path(&["Registry", "HKCU", "Software", "Valve", "Steam"]) else { return Running::default() };
    let num = |v: Option<&str>| v.and_then(|s| parse_num(s));
    let mut app = num(steam.str_at(&["RunningAppID"])).filter(|&a| app_ok(a));
    if app.is_none() {
        if let Some(apps) = steam.get("Apps") {
            app = apps
                .children()
                .iter()
                .filter(|(_, v)| v.str_at(&["Running"]).is_some_and(|r| r == "1"))
                .find_map(|(k, _)| k.parse().ok().filter(|&a| app_ok(a)));
        }
    }
    let account = num(steam.str_at(&["ActiveProcess", "ActiveUser"])).filter(|&a| a != 0);
    Running { app: app.filter(|&a| !is_runtime(a)), account }
}

/// The game processes Steam's `logs/gameprocess_log.txt` says it tracks, oldest first: lines
/// like `AppID 371970 adding PID 43291 as a tracked process` and their `no longer tracking`
/// / `removing PID` counterparts. macOS Steam writes no `RunningAppID`, so this is its signal;
/// the caller checks each PID is still alive.
pub fn tracked_from_log(text: &str) -> Vec<(u32, u32)> {
    let mut out: Vec<(u32, u32)> = Vec::new();
    for line in text.lines() {
        // A new Steam session: whatever the last one tracked is gone, and its PIDs may be reused.
        if line.contains("Client version") {
            out.clear();
            continue;
        }
        if let Some(at) = line.find("] Remove ") {
            if let Some(app) = leading_num(&line[at + 9..]).filter(|_| line.ends_with("from running list")) {
                out.retain(|&(a, _)| a != app);
            }
            continue;
        }
        let Some(at) = line.find("AppID ") else { continue };
        let rest = &line[at + 6..];
        let Some(app) = leading_num(rest) else { continue };
        let Some(p) = rest.find("PID ") else { continue };
        let Some(pid) = leading_num(&rest[p + 4..]) else { continue };
        if !app_ok(app) || pid == 0 {
            continue;
        }
        out.retain(|&(_, q)| q != pid);
        if rest.contains("adding PID") {
            out.push((app, pid));
        }
    }
    out.retain(|&(a, _)| !is_runtime(a));
    out
}

fn leading_num(s: &str) -> Option<u32> {
    let n = s.bytes().take_while(u8::is_ascii_digit).count();
    s[..n].parse().ok()
}

/// Steam writes DWORDs as decimal, and sometimes as `0x…` hex.
fn parse_num(s: &str) -> Option<u32> {
    let s = s.trim();
    match s.strip_prefix("0x").or_else(|| s.strip_prefix("0X")) {
        Some(hex) => u32::from_str_radix(hex, 16).ok(),
        None => s.parse().ok(),
    }
}

/// Steam's own tools that run like games: runtimes, Proton, redistributables, SteamVR.
const RUNTIMES: &[u32] = &[
    228980, 250820, 1070560, 1391110, 1628350, 1493710, 1420170, 1580130, 1887720, 2180100, 2230260, 2348590, 2805730, 3658110,
];

pub fn is_runtime(app: u32) -> bool {
    RUNTIMES.contains(&app)
}

fn runtime_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["proton ", "steam linux runtime", "steamworks common", "steamvr", "steam audio"].iter().any(|p| n.starts_with(p)) || n == "proton"
}

/// An installed app, from its `appmanifest_<id>.acf`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Installed {
    pub app: u32,
    pub name: String,
    /// When Steam last launched it (unix seconds), 0 for never.
    pub last_played: u64,
    pub size_on_disk: u64,
    /// The library folder holding it.
    pub library: PathBuf,
    pub installdir: String,
}

/// Steam's data folder and the libraries it lists.
#[derive(Clone, Debug)]
pub struct Steam {
    pub root: PathBuf,
}

impl Steam {
    pub fn at(root: PathBuf) -> Steam {
        Steam { root }
    }

    /// Every library folder: the data folder's own, then those in `libraryfolders.vdf`.
    pub fn libraries(&self) -> Vec<PathBuf> {
        let mut out = vec![self.root.clone()];
        for file in [self.root.join("steamapps/libraryfolders.vdf"), self.root.join("config/libraryfolders.vdf")] {
            let Ok(text) = std::fs::read_to_string(&file) else { continue };
            let vdf = parse_vdf(&text);
            let Some(folders) = vdf.get("libraryfolders").or_else(|| vdf.get("LibraryFolders")) else { continue };
            for (_, entry) in folders.children() {
                // Old files give the path as the value itself, new ones in a `path` child.
                let path = entry.str().or_else(|| entry.str_at(&["path"]));
                if let Some(p) = path.map(PathBuf::from).filter(|p| p.is_absolute()) {
                    if !out.iter().any(|o| same_dir(o, &p)) {
                        out.push(p);
                    }
                }
            }
            break;
        }
        out
    }

    /// Every installed game, newest played first; runtimes and tools Steam ships are left out.
    pub fn installed(&self) -> Vec<Installed> {
        let mut out: Vec<Installed> = Vec::new();
        for lib in self.libraries() {
            let Ok(dir) = std::fs::read_dir(lib.join("steamapps")) else { continue };
            for e in dir.flatten() {
                let name = e.file_name();
                let Some(name) = name.to_str() else { continue };
                let Some(id) = name.strip_prefix("appmanifest_").and_then(|n| n.strip_suffix(".acf")).and_then(|n| n.parse::<u32>().ok()) else {
                    continue;
                };
                if out.iter().any(|i| i.app == id) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
                if let Some(app) = manifest(&text, &lib) {
                    out.push(app);
                }
            }
        }
        out.sort_by(|a, b| b.last_played.cmp(&a.last_played).then_with(|| a.name.cmp(&b.name)));
        out
    }

    /// The installed app's own name, from its manifest.
    pub fn name_of(&self, app: u32) -> Option<String> {
        self.libraries().into_iter().find_map(|lib| {
            let text = std::fs::read_to_string(lib.join(format!("steamapps/appmanifest_{app}.acf"))).ok()?;
            manifest(&text, &lib).map(|m| m.name)
        })
    }

    /// The pictures Steam keeps for an app, newest layout first: `librarycache/<id>/…` (files in
    /// per-hash folders or at its root), then the flat `<id>_header.jpg` of older clients.
    pub fn local_art(&self, app: u32, kind: Art) -> Option<PathBuf> {
        let cache = self.root.join("appcache/librarycache");
        let dir = cache.join(app.to_string());
        let names: &[&str] = match kind {
            Art::Header => &["header.jpg"],
            Art::Portrait => &["library_600x900.jpg", "library_capsule.jpg"],
            Art::Hero => &["library_hero.jpg"],
            Art::Logo => &["logo.png"],
            Art::Icon => &[],
        };
        if let Ok(entries) = std::fs::read_dir(&dir) {
            let mut best: Option<PathBuf> = None;
            for e in entries.flatten() {
                let p = e.path();
                let file = e.file_name();
                let file = file.to_string_lossy();
                if p.is_dir() {
                    if let Some(hit) = names.iter().map(|n| p.join(n)).find(|c| c.is_file()) {
                        best = Some(hit);
                    }
                } else if names.iter().any(|n| file.as_ref() == *n) {
                    best = best.or(Some(p));
                } else if kind == Art::Icon && is_hash_jpg(&file) {
                    return Some(p);
                }
            }
            if best.is_some() {
                return best;
            }
        }
        let flat = match kind {
            Art::Header => "header.jpg",
            Art::Portrait => "library_600x900.jpg",
            Art::Hero => "library_hero.jpg",
            Art::Logo => "logo.png",
            Art::Icon => "icon.jpg",
        };
        Some(cache.join(format!("{app}_{flat}"))).filter(|p| p.is_file())
    }
}

/// Which of Steam's pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Art {
    /// The 32 px community icon.
    Icon,
    /// 460x215.
    Header,
    /// 600x900 library capsule.
    Portrait,
    Hero,
    Logo,
}

/// The community icon's file name: a 40-hex SHA-1 plus `.jpg`.
fn is_hash_jpg(name: &str) -> bool {
    name.len() == 44 && name.ends_with(".jpg") && name[..40].bytes().all(|b| b.is_ascii_hexdigit())
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

fn manifest(text: &str, library: &Path) -> Option<Installed> {
    let vdf = parse_vdf(text);
    let st = vdf.get("AppState")?;
    let app: u32 = st.str_at(&["appid"])?.trim().parse().ok().filter(|&a| app_ok(a))?;
    let name = super::wire::clean(st.str_at(&["name"])?, 64);
    // StateFlags bit 2 (4) is "fully installed"; a game mid-download still counts once it ran.
    let flags: u32 = st.str_at(&["StateFlags"]).and_then(parse_num).unwrap_or(0);
    if name.is_empty() || is_runtime(app) || runtime_name(&name) || flags & 4 == 0 {
        return None;
    }
    let num = |k: &str| st.str_at(&[k]).and_then(|s| s.trim().parse::<u64>().ok()).unwrap_or(0);
    Some(Installed {
        app,
        name,
        last_played: num("LastPlayed"),
        size_on_disk: num("SizeOnDisk"),
        library: library.to_path_buf(),
        installdir: st.str_at(&["installdir"]).unwrap_or_default().to_string(),
    })
}

/// The account that signed in last, from `config/loginusers.vdf`, for when the registry names
/// none (Steam closed).
pub fn last_account(root: &Path) -> Option<u32> {
    let text = std::fs::read_to_string(root.join("config/loginusers.vdf")).ok()?;
    let vdf = parse_vdf(&text);
    let users = vdf.get("users")?.children();
    let pick = users.iter().find(|(_, u)| u.str_at(&["MostRecent"]) == Some("1")).or_else(|| (users.len() == 1).then(|| &users[0]))?;
    let sid: u64 = pick.0.parse().ok()?;
    u32::try_from(sid.checked_sub(INDIVIDUAL_BASE)?).ok().filter(|&a| a != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const REGISTRY: &str = r#""Registry"
{
	"HKLM"
	{
		"Software"
		{
			"Valve"
			{
				"Steam"
				{
					"SteamPID"		"42893"
				}
			}
		}
	}
	"HKCU"
	{
		"Software"
		{
			"Valve"
			{
				"Steam"
				{
					"RunningAppID"		"246620"
					"ActiveProcess"
					{
						"ActiveUser"		"12345678"
					}
					"Apps"
					{
						"246620"
						{
							"Running"		"1"
							"name"		"Plague Inc"
						}
					}
				}
			}
		}
	}
}
"#;

    #[test]
    fn reads_the_running_game_and_account() {
        let r = running_from_registry(REGISTRY);
        assert_eq!(r.app, Some(246620));
        assert_eq!(r.account, Some(12345678));
        assert_eq!(sid_of_account(12345678).as_deref(), Some("76561197972611406"));
    }

    #[test]
    fn idle_steam_runs_nothing() {
        let idle = REGISTRY.replace("\"246620\"\n", "\"0\"\n").replace("\"Running\"\t\t\"1\"", "\"Running\"\t\t\"0\"");
        assert_eq!(running_from_registry(&idle).app, None);
        assert_eq!(running_from_registry("").app, None);
        assert_eq!(running_from_registry("\"Registry\" { \"HKCU\" {").app, None, "a torn write reads as nothing");
    }

    #[test]
    fn a_running_app_counts_before_running_app_id_is_written() {
        let late = REGISTRY.replace("\"RunningAppID\"\t\t\"246620\"", "");
        assert_eq!(running_from_registry(&late).app, Some(246620));
    }

    #[test]
    fn runtimes_never_show_as_games() {
        let proton = REGISTRY.replace("246620", "1493710");
        assert_eq!(running_from_registry(&proton).app, None);
    }

    #[test]
    fn the_game_process_log_tracks_launches_and_exits() {
        let log = "[2026-12-19 20:15:10] AppID 371970 adding PID 43291 as a tracked process \"/Users/x/Barony.app\"\n\
                   [2026-12-19 20:16:00] AppID 246620 adding PID 500 as a tracked process\n\
                   [2026-12-19 20:17:00] AppID 246620 no longer tracking PID 500, exit code 0\n\
                   [2026-12-19 20:18:00] AppID 1493710 adding PID 9 as a tracked process\n\
                   garbage line AppID x\n";
        assert_eq!(tracked_from_log(log), vec![(371970, 43291)]);
        let quit = format!("{log}[2026-12-19 20:38:25] Remove 371970 from running list\n");
        assert!(tracked_from_log(&quit).is_empty());
        let restarted = format!("{log}[2026-12-20 09:00:00] Client version: 1794536281\n");
        assert!(tracked_from_log(&restarted).is_empty());
    }

    #[test]
    fn hex_dwords_parse() {
        assert_eq!(parse_num("0x3c35c"), Some(246620));
    }

    #[test]
    fn manifests_name_installed_games_and_skip_soundtracks_mid_download() {
        let acf = r#""AppState"
{
	"appid"		"371970"
	"name"		"Barony"
	"StateFlags"		"4"
	"installdir"		"Barony"
	"LastPlayed"		"1797000000"
	"SizeOnDisk"		"1000"
}"#;
        let m = manifest(acf, Path::new("/lib")).unwrap();
        assert_eq!((m.app, m.name.as_str(), m.last_played), (371970, "Barony", 1797000000));
        assert!(manifest(&acf.replace("\"4\"", "\"1026\""), Path::new("/lib")).is_none(), "not fully installed");
        assert!(manifest(&acf.replace("Barony\"\n\t\"State", "Proton 9.0\"\n\t\"State"), Path::new("/lib")).is_none());
    }

    #[test]
    fn library_folders_both_layouts() {
        let new = r#""libraryfolders" { "0" { "path" "/a/Steam" "apps" { "10" "1" } } "1" { "path" "/b/lib" } }"#;
        let old = r#""LibraryFolders" { "TimeNextStatsReport" "1" "1" "/b/lib" }"#;
        for text in [new, old] {
            let v = parse_vdf(text);
            let f = v.get("libraryfolders").unwrap();
            let paths: Vec<_> = f.children().iter().filter_map(|(_, e)| e.str().or_else(|| e.str_at(&["path"]))).filter(|p| p.starts_with('/')).collect();
            assert!(paths.contains(&"/b/lib"));
        }
    }

    #[test]
    fn escapes_comments_and_conditionals() {
        let v = parse_vdf("// c\n\"a\" { \"k\" \"say \\\"hi\\\"\" [$WIN32] \"b\" bare }");
        assert_eq!(v.str_at(&["a", "k"]), Some("say \"hi\""));
        assert_eq!(v.str_at(&["a", "b"]), Some("bare"));
    }

    #[test]
    fn deep_or_hostile_input_stays_bounded() {
        let deep = "\"a\" {".repeat(10_000);
        let _ = parse_vdf(&deep);
        let _ = parse_vdf("\"\\");
    }

    #[test]
    fn store_items_parse_into_checked_urls() {
        let v: serde_json::Value = serde_json::from_str(r#"{"response":{"store_items":[
            {"item_type":0,"type":0,"id":730,"success":1,"name":"Counter-Strike 2","appid":730,"assets":{
                "header":"162664aa5da85f418105350c5d67ca565f6c3713/header.jpg",
                "library_capsule":"library_600x900.jpg",
                "community_icon":"8dbc71957312bbd3baea65848b545be9eae2a355"}},
            {"id":1,"success":42},
            {"id":5,"type":11,"success":1,"name":"Evil","appid":5,"assets":{"header":"../../x.jpg","community_icon":"zz"}}
        ]}}"#).unwrap();
        let items = parse_items(&v);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].name, "Counter-Strike 2");
        assert_eq!(
            items[0].icon.as_deref(),
            Some("https://cdn.cloudflare.steamstatic.com/steamcommunity/public/images/apps/730/8dbc71957312bbd3baea65848b545be9eae2a355.jpg")
        );
        assert_eq!(
            items[0].header.as_deref(),
            Some("https://shared.akamai.steamstatic.com/store_item_assets/steam/apps/730/162664aa5da85f418105350c5d67ca565f6c3713/header.jpg")
        );
        assert!(items.iter().all(|i| [&i.icon, &i.header, &i.portrait].iter().all(|u| u.as_deref().is_none_or(art_ok))));
        assert_eq!((items[1].icon.as_ref(), items[1].header.as_ref()), (None, None), "hostile paths dropped");
        assert!(items[0].is_game() && !items[1].is_game(), "soundtracks aren't games");
        assert!(items_url(&[730, 10]).starts_with("https://api.steampowered.com/IStoreBrowseService/GetItems/v1/?input_json="));
    }

    #[test]
    fn sids_and_links_are_checked() {
        assert!(sid_ok("76561197960287930").is_some());
        assert!(sid_ok("76561197960265728").is_none(), "account 0");
        assert!(sid_ok("1234").is_none());
        assert!(sid_ok("7656119796028793a").is_none());
        assert_eq!(profile_uri("76561197960287930").as_deref(), Some("steam://url/SteamIDPage/76561197960287930"));
        assert_eq!(store_url(730), "https://store.steampowered.com/app/730/");
        assert!(!app_ok(0) && app_ok(730) && !app_ok(MAX_APP + 1));
    }
}
