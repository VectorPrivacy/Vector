//! TinyASR: one small recogniser per language group, with tinylid naming the language first.
//! The files are public model weights, fetched once and checked against the hashes pinned here.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, MutexGuard};

use futures_util::StreamExt as _;
use sha2::Digest as _;
use tauri::{AppHandle, Emitter as _, Runtime};

use crate::whisper::{TimedText, TranscriptionResult, TranscriptionSection};

/// The name it goes by in the model setting.
pub const NAME: &str = "tinyasr";

const BASE: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/92e3cd22052e233b2eec70f91f5fafb6ceda338b/models";

/// One file as published, gzipped: `name` is what it unpacks to.
struct File {
    name: &'static str,
    bytes: u64,
    sha256: &'static str,
    /// Of the unpacked file.
    plain: &'static str,
}

struct Pack {
    file: File,
    langs: &'static [&'static str],
}

const DETECTOR: File = File { name: "tinylid.bin", bytes: 3877996, sha256: "40237963d6012b31ac8a62a3efe887f0a1a1a07ed6dd99bf0b3e48b739029876", plain: "fd4535843d26625a3267b5ca269e145007c62188da718672930bb409653e64bc" };
const VAD: File = File { name: "silero_vad.onnx", bytes: 1936861, sha256: "4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13", plain: "f6f4407b41e05e277e7f5cfd9b9ae957b1dfe763c6076a934734c0b448e09b31" };

/// A language is heard by the first pack listing it.
const PACKS: &[Pack] = &[
    Pack { file: File { name: "en.tzf", bytes: 35370459, sha256: "90099a89382206519d84202a902d818cac6779187932e2b1f4571c48ba314574", plain: "23bdcaa1fa8d67162e9445edf5940ab615dd761c69729337292efb5453e732bb" }, langs: &["en"] },
    Pack { file: File { name: "en-es-it-pt.tzf", bytes: 32201841, sha256: "7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20", plain: "93d31b5893148bc52012611ad0075fd84d1b51eee5b32bac8fca39fa1c8afdf3" }, langs: &["es", "it", "pt"] },
    Pack { file: File { name: "en-ru-uk.tzf", bytes: 33400935, sha256: "5215d4e6c90b9c119f1267862d83833ba5b6ea9c28c5df4ebefe4265e26f2f53", plain: "78ab8bfdf294829dcc804ec9403283bb9ce4e69483ea59812c49ea5934b7ee69" }, langs: &["ru", "uk"] },
    Pack { file: File { name: "fr-de.tzf", bytes: 32274593, sha256: "bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226", plain: "18d414e8063fc51930fde88790432d1072043f8a23962c494371471d3cdbb4dc" }, langs: &["fr", "de"] },
    Pack { file: File { name: "nl-sv-no-da-is-af.tzf", bytes: 38278216, sha256: "f3953e13b986071c11fc333ae6d9ca973fc0a67e9364fb5203e4ac7082e8d234", plain: "e1e95c3cee91f2c3f812ef772588260b91312858924b791976af831baa1604be" }, langs: &["nl", "sv", "no", "da", "is", "af"] },
    Pack { file: File { name: "pl-cs-sk.tzf", bytes: 31813763, sha256: "66ecf9a7b787e9dc77e8b1eb56357e38f309101ea8c531825b34961f8da891fd", plain: "85fe86f3c4dd21c290d8e564def1b3c0b45c92590a39f17baf3205d16189ca84" }, langs: &["pl", "cs", "sk"] },
    Pack { file: File { name: "tr-az.tzf", bytes: 31313496, sha256: "8c24de3262e4615cb0734a32be7ebf9e48eaddf60d9a9bfd4f95d16bb0691a78", plain: "7026d94521e77c9a85daa14a24a5b255cb27fce9455de2bb4d1c92a3ff2cd3e6" }, langs: &["tr", "az"] },
    Pack { file: File { name: "id-ms.tzf", bytes: 31307736, sha256: "5f4dc3a9a59b4ffbac3dfcef3cbd487c1859cb3967f38c1400e7a85230ae7eac", plain: "6cf71c6dff66da4e56b82cba4aa1b2042674cd3da3ba599e84e9fdf9b3533b3b" }, langs: &["id", "ms"] },
    Pack { file: File { name: "ar.tzf", bytes: 31288180, sha256: "ab77dcb6a17fd2b4b0d0ecf1534f6b1147ab28dbabcd6e5a4c4340bdd5eeb4e3", plain: "9d7104277ee5cb5e6e2b66ad135ea1eea841ea43b1eb4108227e1ad47bcfaf41" }, langs: &["ar"] },
    Pack { file: File { name: "hi-mr-ur.tzf", bytes: 31845582, sha256: "e3e961db0dfb0fc7508b70015280a1e7aae97d5a458840ca08b7d475e59a94ed", plain: "8b936c34c4aa1857425c016e5e304db87419129d3509835fd539ade5ddd4a133" }, langs: &["hi", "mr", "ur"] },
    Pack { file: File { name: "zh.tzf", bytes: 37248428, sha256: "533cd1ccf30fc6f4e0308dfa81f80f0323bacc51a927c1850a24e7a8e176bb59", plain: "77e634e6b16298862169df056b9f279dc9d4fd13f982eccc4f690c86a35e1bdd" }, langs: &["zh"] },
    Pack { file: File { name: "yue.tzf", bytes: 39728127, sha256: "8e7cce5aed5c546930259bb7f0eb5073b72194c2a403775b5b30e00c32fec29e", plain: "a1976fee77ded43003a17bfd6c77645b264c79b3d09543e2bb07d26fa648132c" }, langs: &["yue"] },
    Pack { file: File { name: "ja.tzf", bytes: 38764152, sha256: "a45ae9ceefd835f445129186d305162ee40a2c7603b2c8bd762e4a51cbb303d7", plain: "a26b9d0a81371d26fd8bb53feff6488051496d9843da86a74f5838dc560b6da8" }, langs: &["ja"] },
    Pack { file: File { name: "ko.tzf", bytes: 37771646, sha256: "90628502ceb88b0d06f7d47a0d01f2a2c5be7ff5df940050c8a58837396a24f0", plain: "e35c44fd5da9f41daed7a7a2f18ef5cf3c00946a828de698258a28dce367dc4b" }, langs: &["ko"] },
    Pack { file: File { name: "vi.tzf", bytes: 36794068, sha256: "57435cb0ccc03aabd571b15fe550dcb5474f7abc75d4e7f541aaa7d5cf6d25fe", plain: "6c4f2ad58ad6444bae8c636c98d0ed6ef8305f266bac5769d948dcb366ade31f" }, langs: &["vi"] },
    Pack { file: File { name: "el.tzf", bytes: 35845004, sha256: "d3f8672c1908d2bcc34c92ee33b32ea89deea0c0e94559b923d5b4a7f3cc2361", plain: "1812d4438bf59356ffc03658f2a6889b59a7dec00269f3735a0c7465e55c5c6a" }, langs: &["el"] },
    Pack { file: File { name: "he.tzf", bytes: 37799563, sha256: "dcda824d137c690816796803af6dfccaab82beb3a1d9387e446803b12aa2d365", plain: "5e31c234cc34fa53237b0064ddf077f2d82379948b7897390817b63c9e6e02bf" }, langs: &["he"] },
    Pack { file: File { name: "fa.tzf", bytes: 35815690, sha256: "88dce8f9af55e337f325834222808017fe5764a35e5a8ac52375b4779808e71f", plain: "a80a02ad9ebf8d07b44ab748f7117a76406dab060b4db24d919095e4aab18d8e" }, langs: &["fa"] },
    Pack { file: File { name: "ro-sq.tzf", bytes: 36809390, sha256: "3ded1e7a2330cf38ebabbf1521d90f91ab6f3c32fbf01be009910fc190546d91", plain: "4e87e1938a0ec5c6e709c9e8188cb206e70c85abaa02097ce4ea2d7e6da335bf" }, langs: &["ro", "sq"] },
    Pack { file: File { name: "bg-sr-hr-bs-sl-mk.tzf", bytes: 36792910, sha256: "5a0818f88129b4ca15a6e5684901329a056661d9b8b8025d69ac8bb242d9d189", plain: "e368b3d48c6cf6d33f7b601eda3eed32c29240ac84ee03950daedcc41e4f9eb3" }, langs: &["bg", "sr", "hr", "bs", "sl", "mk"] },
    Pack { file: File { name: "hu-fi-et.tzf", bytes: 37774766, sha256: "1a9748a89206e1dd0d34111d36e9c26e6ce81118da9258287601adcaaebca353", plain: "0195c174615b8ebf537631b4d7e701afccb4267fbca371d0db6b58ab89790566" }, langs: &["hu", "fi", "et"] },
    Pack { file: File { name: "lt-lv.tzf", bytes: 36807639, sha256: "908d833e27a77289c20ff114b9567e45836d33eb7b79af037df649906b7d6991", plain: "6b9cd898258b9e7eef85879e0b41a2af56e91ca6975aa5a570ef3e5f3b388148" }, langs: &["lt", "lv"] },
    Pack { file: File { name: "be.tzf", bytes: 36771925, sha256: "550c75a2e67f7d9a8f9a294a30d174ea3d4e6823035ce7905581f034c406f744", plain: "9a7deed4e0a6d5e9a6c700b4f50a450fccd0866c13aebea8cd6600aca3491e40" }, langs: &["be"] },
    Pack { file: File { name: "ka-hy.tzf", bytes: 36813389, sha256: "28977ea8f4dae34968e1bc8f717dc8c34773fdbad97e5991c4fa369e22e5d73b", plain: "597b4283e5d0656afa6442e6e01d080370b4706e089fc518c429cc75a971d2df" }, langs: &["ka", "hy"] },
    Pack { file: File { name: "kk-ky.tzf", bytes: 37766858, sha256: "9af0bc3bb49824d7c5e02a9f81118b19d5d8984af75479a8ab18e8e0ccc7bd12", plain: "10a4794ec58ad81a25be9e41e15c06f7a0e8fb567091730cdf69309a50a094fd" }, langs: &["kk", "ky"] },
    Pack { file: File { name: "tg.tzf", bytes: 36742394, sha256: "362f72d70df36b7c7dfeb78b440165d2c3035468dcb39eed0997aa371ebe2f69", plain: "1b08f1e609a6d5f92e7f1e38ef9177318736edba49846278df07078a0ae0fd21" }, langs: &["tg"] },
    Pack { file: File { name: "tk.tzf", bytes: 36778359, sha256: "17c8a03f92f6a80f3d20536fea81b685b8fe801f7b2226c767cf0f27fb27c967", plain: "949368e54cf9627e7efb169359b4efbc371a05f72db30a0065d5cb939d579fac" }, langs: &["tk"] },
    Pack { file: File { name: "tt-ba.tzf", bytes: 37754681, sha256: "3417ec872ce7cd9fff0935534a01d788d05b66d5c3e1b6c84f2b46d020442052", plain: "ec7282b816c9a8f2086b3ca97ee88a585f14b576c27fed3679b79039700b326c" }, langs: &["tt", "ba"] },
    Pack { file: File { name: "uz.tzf", bytes: 34192838, sha256: "28593eb4d94907077162a508c3953913e25ee1ae7e1c49888812e86e4a955546", plain: "1d792a998e99f902e9fb5222efcbf9c0672bcd933f7b547f796dc5e29586058a" }, langs: &["uz"] },
    Pack { file: File { name: "mn.tzf", bytes: 36715471, sha256: "4ad0c074a4996f2e7de27a96504b5967fb53dc218b1c701c7c7b34d87f50f295", plain: "499b413f1e53cedb90c535c62ed024622130e67bfe0762fcf4b8a075b583d32d" }, langs: &["mn"] },
    Pack { file: File { name: "am.tzf", bytes: 36730123, sha256: "51a75b6df8bdc1b1d220015c5a9849499dfe63b8e1c59b7e9d4fa5777f6bb827", plain: "a055c0c0e7b50a5ee20f1a7185f8da096138e3f6f863abac93cb2eae8f4b59e6" }, langs: &["am"] },
    Pack { file: File { name: "bn.tzf", bytes: 35834382, sha256: "acf676cdf33b97072f83224a5af7af105f1a4d86d7e448b6a4afc5d387cba791", plain: "4ffebaba81f6b29ea4a17e36c7027469b582ef53bd813c640176db3418bb8d04" }, langs: &["bn"] },
    Pack { file: File { name: "gu-bn-pa-si-or-as.tzf", bytes: 38290793, sha256: "5199fb8981ed019731d7baa1b078043607814b9c10ee76f0ef741a4583d9c83d", plain: "51e11a0bd0b8f4d5ca1f5fd30211fb9f5f06e9de6a19a7a14af079e7c96bbab1" }, langs: &["gu", "pa", "si", "or", "as"] },
    Pack { file: File { name: "ta-te-kn-ml.tzf", bytes: 38749394, sha256: "650a602c38c3472f0edc7aed79419fa059dc1b8887dc2e49e2333503add04853", plain: "f00f25e36f8c93b2fa5dc013551082da6084efc23154eab9f60aaf35500659e4" }, langs: &["ta", "te", "kn", "ml"] },
    Pack { file: File { name: "th-lo.tzf", bytes: 36804870, sha256: "0293cfe94a3a344c308365e348570427d6436f7bcc737da961d69eedc4c2b7d8", plain: "2d80ed75a6ac3e7e7bf7a584f8ec3c879e82f100e5d0a5559147623e1764a42e" }, langs: &["th", "lo"] },
    Pack { file: File { name: "en-km.tzf", bytes: 30127841, sha256: "3c967ecf85208ef859f8610084df306b844f01a82f072aeda1413f960774d590", plain: "5ab914b9d8e694ebfbb97483e732b0988ba2921baf4d36ce65f75182ca8d92d1" }, langs: &["km"] },
    Pack { file: File { name: "my.tzf", bytes: 35838550, sha256: "d0deec7b8c745e5f66424c3b98e745d300b0c5f881372a040216dfcbdffda7ce", plain: "98a6517d220300f8fe9ff2a40b54097a0157149f2efbdf3bc453377b4c65ea09" }, langs: &["my"] },
    Pack { file: File { name: "ku.tzf", bytes: 36787158, sha256: "142e1985f19571e75761fecd7d40d27d67f6c21090e4245cdebbb28205b08ae8", plain: "0c0a05fb7876b20ebe3abbe58ccddf56f2294561bd75ee175e4a8939f26d20ca" }, langs: &["ku-Sorani", "ku-Kurmanji"] },
];

/// Megabytes a first use downloads: the detector and one language.
pub const SIZE_MB: usize = 41;
pub const RAM_MB: usize = 400;

/// How much a sender's own languages count: one they always write is ten times as likely.
const HINT_WEIGHT: f32 = 9.0;

/// Beside the Whisper models.
fn dir<R: Runtime>(handle: &AppHandle<R>) -> Result<PathBuf, String> {
    Ok(crate::whisper::models_dir(handle)?.with_file_name("tinyasr"))
}

/// The part of a language code the packs and the app agree on.
fn base(code: &str) -> &str {
    code.split(['-', '_']).next().unwrap_or(code)
}

fn pack_for(lang: &str) -> Option<&'static Pack> {
    PACKS
        .iter()
        .find(|p| p.langs.contains(&lang))
        .or_else(|| PACKS.iter().find(|p| p.langs.iter().any(|l| base(l) == base(lang))))
}

/// English's pack before `en.tzf`: it goes on reading English until that one has arrived.
const FORMER_EN: &str = "en-es-it-pt.tzf";

/// The pack to read with now: the former English one where only that is here.
fn on_hand(dir: &Path, wanted: &'static Pack) -> &'static Pack {
    if wanted.langs != ["en"] || dir.join(wanted.file.name).exists() || !dir.join(FORMER_EN).exists() {
        return wanted;
    }
    PACKS.iter().find(|p| p.file.name == FORMER_EN).unwrap_or(wanted)
}

/// Whether TinyASR can write down speech in `lang`.
pub fn covers(lang: &str) -> bool {
    pack_for(lang).is_some()
}

/// The detector and voice activity model are here; language packs arrive as they are needed.
pub fn is_downloaded<R: Runtime>(handle: &AppHandle<R>) -> bool {
    dir(handle).is_ok_and(|d| d.join(DETECTOR.name).exists() && d.join(VAD.name).exists())
}

pub async fn download<R: Runtime>(handle: &AppHandle<R>) -> Result<(), String> {
    fetch(handle, &VAD, None).await?;
    fetch(handle, &DETECTOR, None).await.map(drop)
}

pub fn delete<R: Runtime>(handle: &AppHandle<R>) -> bool {
    DELETIONS.fetch_add(1, Ordering::SeqCst);
    unload();
    dir(handle).is_ok_and(|d| !d.exists() || std::fs::remove_dir_all(d).is_ok())
}

/// A downloaded language file.
pub struct Installed {
    pub file: &'static str,
    /// The languages read from it.
    pub langs: &'static [&'static str],
    pub bytes: u64,
}

pub fn installed<R: Runtime>(handle: &AppHandle<R>) -> Vec<Installed> {
    dir(handle).map_or_else(|_| Vec::new(), |d| installed_in(&d))
}

fn installed_in(dir: &Path) -> Vec<Installed> {
    PACKS
        .iter()
        .filter_map(|p| {
            let bytes = std::fs::metadata(dir.join(p.file.name)).ok()?.len();
            Some(Installed { file: p.file.name, langs: p.langs, bytes })
        })
        .collect()
}

/// Deletes one language file, waiting out a transcription that is using it.
pub fn delete_pack<R: Runtime>(handle: &AppHandle<R>, file: &str) -> bool {
    dir(handle).is_ok_and(|d| delete_pack_in(&d, file))
}

/// Only a published name is deleted, so nothing outside the folder can be named.
fn delete_pack_in(dir: &Path, file: &str) -> bool {
    let Some(pack) = PACKS.iter().find(|p| p.file.name == file) else { return false };
    let mut held = loaded();
    if let Some(l) = held.as_mut().filter(|l| l.pack.as_ref().is_some_and(|(n, _)| *n == pack.file.name)) {
        l.pack = None;
    }
    let path = dir.join(pack.file.name);
    !path.exists() || std::fs::remove_file(path).is_ok()
}

/// Set by [`cancel_download`], cleared as a download starts.
static CANCELLED: AtomicBool = AtomicBool::new(false);
/// One download at a time: two would write the same part file. Holds the files found whole.
static FETCHING: tokio::sync::Mutex<Vec<PathBuf>> = tokio::sync::Mutex::const_new(Vec::new());

pub fn cancel_download() {
    CANCELLED.store(true, Ordering::SeqCst);
}

async fn stopped() {
    while !CANCELLED.load(Ordering::SeqCst) {
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
}

/// The unpacked file, downloaded first where it isn't here.
async fn fetch<R: Runtime>(handle: &AppHandle<R>, file: &File, language: Option<&str>) -> Result<PathBuf, String> {
    let dir = dir(handle)?;
    let path = dir.join(file.name);
    let mut whole = FETCHING.lock().await;
    if path.exists() {
        // The loaders are only handed what was published: a file gone bad is fetched again.
        if whole.contains(&path) || digest_of(&path).is_ok_and(|d| d == file.plain) {
            if !whole.contains(&path) {
                whole.push(path.clone());
            }
            return Ok(path);
        }
        let _ = std::fs::remove_file(&path);
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    CANCELLED.store(false, Ordering::SeqCst);
    let part = dir.join(format!("{}.gz.part", file.name));
    let mut about = serde_json::json!({ "tinyasr": true, "fetch": file.name, "language": language });
    // Raced, as a connection that stalled has no chunk to notice the press at.
    let got = tokio::select! {
        got = download_to(handle, file, &part, Some(&about)) => got,
        () = stopped() => Err("Download cancelled".to_string()),
    };
    let got = got.and_then(|()| unpack(&part, &path));
    let _ = std::fs::remove_file(&part);
    // Said whether it landed or not, so nothing keeps spinning.
    about["done"] = true.into();
    about["progress"] = 100.into();
    let _ = handle.emit("whisper_download_progress", about);
    got.map(|()| path)
}

/// One upgrade at a time.
static UPGRADING: AtomicBool = AtomicBool::new(false);
/// Counts [`delete`]s, so an upgrade in flight doesn't bring files back.
static DELETIONS: AtomicU32 = AtomicU32::new(0);

/// Fetches the pack replacing the former English one, in the background and unannounced, so no
/// transcription waits on it or shows its progress. A failure is retried at the next one.
fn upgrade<R: Runtime>(handle: &AppHandle<R>, file: &'static File) {
    if UPGRADING.swap(true, Ordering::SeqCst) {
        return;
    }
    let handle = *handle;
    // spawn-detached: app-wide model files, no account state.
    tokio::spawn(async move {
        let deletions = DELETIONS.load(Ordering::SeqCst);
        let deleted = async {
            while DELETIONS.load(Ordering::SeqCst) == deletions {
                tokio::time::sleep(std::time::Duration::from_millis(200)).await;
            }
        };
        if let Ok(dir) = dir(&handle) {
            let part = dir.join(format!("{}.gz.upgrade", file.name));
            let got = tokio::select! {
                got = download_to(&handle, file, &part, None) => got,
                () = deleted => Err("deleted".to_string()),
            };
            if got.is_ok() {
                // Held so a fetch of the same file can't unpack over this one.
                let _whole = FETCHING.lock().await;
                if DELETIONS.load(Ordering::SeqCst) == deletions && !dir.join(file.name).exists() {
                    let _ = unpack(&part, &dir.join(file.name));
                }
            }
            let _ = std::fs::remove_file(&part);
        }
        UPGRADING.store(false, Ordering::SeqCst);
    });
}

/// Progress is reported only where `about` says what to call it.
async fn download_to<R: Runtime>(handle: &AppHandle<R>, file: &File, part: &Path, about: Option<&serde_json::Value>) -> Result<(), String> {
    let client = vector_core::net::build_http_client_with_options(None, Some(vector_core::net::transfer_stall()), true)?;
    let url = format!("{BASE}/{}.gz", file.name);
    let mut out = std::fs::File::create(part).map_err(|e| e.to_string())?;
    let mut hash = sha2::Sha256::new();
    let (mut got, mut tries, mut percent) = (0u64, 0u8, 0u64);
    let started = std::time::Instant::now();
    while got < file.bytes {
        let mut request = vector_core::net::proxied_request(&client, reqwest::Method::GET, &url).await;
        if got > 0 {
            request = request.header(reqwest::header::RANGE, format!("bytes={got}-"));
        }
        let failed = match request.send().await {
            Ok(r) if r.status().as_u16() == if got > 0 { 206 } else { 200 } => {
                let mut stream = r.bytes_stream();
                loop {
                    let Some(chunk) = stream.next().await else { break "the download ended early".to_string() };
                    let chunk = match chunk {
                        Ok(c) => c,
                        Err(e) => break e.to_string(),
                    };
                    got += chunk.len() as u64;
                    if got > file.bytes {
                        return Err("the download is larger than the published file".into());
                    }
                    hash.update(&chunk);
                    out.write_all(&chunk).map_err(|e| e.to_string())?;
                    let now = got * 100 / file.bytes;
                    if let Some(about) = about.filter(|_| now != percent) {
                        percent = now;
                        let mut event = about.clone();
                        event["progress"] = now.into();
                        event["downloaded_bytes"] = got.into();
                        event["total_bytes"] = file.bytes.into();
                        event["speed_bps"] = ((got as f64 / started.elapsed().as_secs_f64().max(0.001)) as u64).into();
                        let _ = handle.emit("whisper_download_progress", event);
                    }
                    if got == file.bytes {
                        break String::new();
                    }
                }
            }
            Ok(r) => format!("HTTP error: {}", r.status()),
            Err(e) => e.to_string(),
        };
        if got < file.bytes {
            tries += 1;
            if tries > 5 {
                return Err(failed);
            }
            tokio::time::sleep(std::time::Duration::from_secs(u64::from(tries))).await;
        }
    }
    if hex(hash) != file.sha256 {
        return Err("the download doesn't match the published file".into());
    }
    Ok(())
}

fn hex(hash: sha2::Sha256) -> String {
    hash.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

fn digest_of(path: &Path) -> std::io::Result<String> {
    let mut hash = sha2::Sha256::new();
    let mut file = std::fs::File::open(path)?;
    let mut buf = vec![0u8; 1 << 20];
    loop {
        match std::io::Read::read(&mut file, &mut buf)? {
            0 => return Ok(hex(hash)),
            n => hash.update(&buf[..n]),
        }
    }
}

/// Gunzip `from` beside `to`, which takes its name only once whole.
fn unpack(from: &Path, to: &Path) -> Result<(), String> {
    let whole = to.with_extension("part");
    let io = |e: std::io::Error| e.to_string();
    let mut gz = flate2::read::GzDecoder::new(std::fs::File::open(from).map_err(io)?).take(256 << 20);
    let mut out = std::fs::File::create(&whole).map_err(io)?;
    std::io::copy(&mut gz, &mut out).map_err(io)?;
    std::fs::rename(&whole, to).map_err(io)
}

struct Loaded {
    detector: Option<tinyasr::lid::Model>,
    pack: Option<(&'static str, tinyasr::Models)>,
    used: std::time::Instant,
}

static LOADED: Mutex<Option<Loaded>> = Mutex::new(None);
static QUIT: AtomicBool = AtomicBool::new(false);

fn loaded() -> MutexGuard<'static, Option<Loaded>> {
    LOADED.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn unload() {
    *loaded() = None;
}

/// Drop the models once they have sat idle past `ttl`; never waits on a running transcription.
pub fn check_idle(ttl: std::time::Duration) -> bool {
    let Ok(mut l) = LOADED.try_lock() else { return false };
    if l.as_ref().is_some_and(|l| l.used.elapsed() >= ttl) {
        *l = None;
        return true;
    }
    false
}

/// What the detector makes of a recording.
pub struct Spoken {
    pub language: String,
    pub sure: f32,
    /// The language and seconds of speech, where the recording names it clearly with no lean at
    /// all: only this is learnt from, so a lean can't feed on itself.
    pub clear: Option<(String, f32)>,
}

/// How sure the unleaned detector must be, over how much speech, for [`Spoken::clear`].
const CLEAR_SURE: f32 = 0.8;
const CLEAR_SECONDS: f32 = 3.0;

/// The language spoken, leaning on `usual`, the shares of the languages the speaker is known to
/// use. `None` where nobody is heard speaking.
pub async fn detect<R: Runtime>(handle: &AppHandle<R>, pcm: &[f32], usual: &[(String, f32)]) -> Result<Option<Spoken>, String> {
    let vad = fetch(handle, &VAD, None).await?;
    let detector = fetch(handle, &DETECTOR, None).await?;
    let mut guard = loaded();
    let l = guard.get_or_insert_with(|| Loaded { detector: None, pack: None, used: std::time::Instant::now() });
    l.used = std::time::Instant::now();
    if l.detector.is_none() {
        let mut m = tinyasr::lid::Model::from_file(&detector).map_err(str::to_string)?;
        m.set_vad(&std::fs::read(&vad).map_err(|e| e.to_string())?).map_err(str::to_string)?;
        m.set_threads(crate::whisper::whisper_threads() as usize);
        l.detector = Some(m);
    }
    let m = l.detector.as_ref().unwrap();
    // The detector reads at most 30 s of speech; two minutes is plenty to find it.
    let speech = m.speech(&pcm[..pcm.len().min(120 * 16_000)]).unwrap_or_default();
    if speech.is_empty() {
        return Ok(None);
    }
    let probs = m.predict_parallel(&speech, tinyasr::lid::Mode::Fast);
    let seconds = (speech.len() as f32 / 16_000.0).min(30.0);
    Ok(judge(m.languages(), &probs, usual, seconds))
}

fn judge(langs: &[String], probs: &[f32], usual: &[(String, f32)], seconds: f32) -> Option<Spoken> {
    let (language, sure) = best(langs, probs, usual)?;
    let clear = best(langs, probs, &[])
        .filter(|(_, p)| *p >= CLEAR_SURE && seconds >= CLEAR_SECONDS)
        .map(|(l, _)| (l, seconds));
    Some(Spoken { language, sure, clear })
}

fn best(langs: &[String], probs: &[f32], usual: &[(String, f32)]) -> Option<(String, f32)> {
    let weighed = |lang: &str, p: f32| {
        let share: f32 = usual.iter().filter(|(l, _)| base(l) == base(lang)).map(|(_, s)| s).sum();
        p * (1.0 + HINT_WEIGHT * share.min(1.0))
    };
    let mut total = 0.0;
    let mut top: Option<(&str, f32)> = None;
    for (lang, &p) in langs.iter().zip(probs) {
        let w = weighed(lang, p);
        total += w;
        if lang != "other" && top.is_none_or(|(_, t)| w > t) {
            top = Some((lang, w));
        }
    }
    top.map(|(l, w)| (l.to_string(), w / total.max(f32::EPSILON)))
}

/// Stops a transcription at quit.
pub fn abort() {
    QUIT.store(true, Ordering::Relaxed);
}

/// Write down 16 kHz mono speech in `lang`, which [`covers`] must hold.
pub async fn transcribe<R: Runtime>(
    handle: &AppHandle<R>,
    pcm: &[f32],
    lang: &str,
    confidence: f32,
    cancel: Option<&AtomicBool>,
) -> Result<TranscriptionResult, String> {
    let pack = pack_for(lang).ok_or_else(|| format!("TinyASR has no model for {lang}"))?;
    let vad = fetch(handle, &VAD, None).await?;
    let wanted = pack;
    let pack = on_hand(&dir(handle)?, wanted);
    let file = fetch(handle, &pack.file, Some(base(lang))).await?;
    if pack.file.name != wanted.file.name {
        upgrade(handle, &wanted.file);
    }
    let mut guard = loaded();
    let l = guard.get_or_insert_with(|| Loaded { detector: None, pack: None, used: std::time::Instant::now() });
    if l.pack.as_ref().is_none_or(|(name, _)| *name != pack.file.name) {
        // One language group resident at a time.
        l.pack = None;
        let mut m = tinyasr::Models::load_file(&file, &vad).map_err(str::to_string)?;
        m.set_threads(crate::whisper::whisper_threads() as usize);
        l.pack = Some((pack.file.name, m));
    }
    let models = &l.pack.as_ref().unwrap().1;
    let mut t = tinyasr::Transcription::new(models, lang, tinyasr::DEFAULT_BEAM)?;
    let stopped = || QUIT.load(Ordering::Relaxed) || cancel.is_some_and(|c| c.load(Ordering::Relaxed));
    let mut words = Vec::new();
    for chunk in pcm.chunks(5 * 16_000) {
        if stopped() {
            return Err("cancelled".into());
        }
        t.push(chunk);
        words.extend(t.by_ref().flatten());
    }
    t.finish();
    words.extend(t.flatten());
    l.used = std::time::Instant::now();
    let language = base(lang);
    let country = vector_whisper::language_id(language).map_or("auto", |id| crate::whisper::country(id as i32));
    Ok(TranscriptionResult {
        sections: sections(&words, confidence),
        lang: country.to_string(),
        language: language.to_string(),
        confidence,
    })
}

/// Scripts written without spaces between words.
fn unspaced(c: char) -> bool {
    matches!(c, '\u{0E00}'..='\u{0EFF}' | '\u{1000}'..='\u{109F}' | '\u{1780}'..='\u{17FF}' | '\u{3040}'..='\u{30FF}' | '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}')
}

/// A word's timed pieces. A language written without spaces can come back as one "word" a whole
/// sentence long, so its characters share the word's span for the reading highlight to follow.
fn pieces(w: &tinyasr::Word, text: &str) -> Vec<TimedText> {
    let ms = |s: f32| (s.max(0.0) * 1000.0) as i64;
    let count = text.chars().filter(|&c| unspaced(c)).count();
    if count < 2 {
        return vec![TimedText { text: text.to_string(), at: ms(w.start) }];
    }
    let step = (w.end - w.start).max(0.0) / count as f32;
    let mut out: Vec<TimedText> = Vec::new();
    let mut seen = 0;
    for c in text.chars() {
        let at = ms(w.start + step * seen as f32);
        match out.last_mut() {
            // Marks, punctuation and Latin letters stay with the piece before.
            Some(last) if !unspaced(c) || last.text.trim().is_empty() => last.text.push(c),
            _ => out.push(TimedText { text: c.to_string(), at }),
        }
        seen += usize::from(unspaced(c));
    }
    out
}

/// Words gathered into sentences, a pause or an end mark closing each.
fn sections(words: &[tinyasr::Word], confidence: f32) -> Vec<TranscriptionSection> {
    let ms = |s: f32| (s.max(0.0) * 1000.0) as i64;
    let mut out: Vec<TranscriptionSection> = Vec::new();
    let (mut open, mut ended) = (false, 0.0f32);
    for w in words {
        if !open || w.start - ended > 0.8 {
            out.push(TranscriptionSection { text: String::new(), at: ms(w.start), confidence, tokens: Vec::new() });
        }
        let section = out.last_mut().unwrap();
        let text = if w.join { w.text.clone() } else { format!(" {}", w.text) };
        section.text.push_str(&text);
        section.tokens.extend(pieces(w, &text));
        open = !w.text.ends_with(['.', '?', '!', '。', '？', '！', '।', '۔', '؟']);
        ended = w.end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{best, covers, delete_pack_in, installed_in, judge, on_hand, pack_for, sections};

    #[test]
    fn a_language_is_found_by_its_base_code() {
        assert_eq!(pack_for("en").unwrap().file.name, "en.tzf");
        assert_eq!(pack_for("pt").unwrap().file.name, "en-es-it-pt.tzf");
        assert_eq!(pack_for("zh").unwrap().file.name, "zh.tzf");
        assert!(covers("no") && covers("ku-Sorani"));
        assert!(!covers("sw") && !covers("cy"));
    }

    #[test]
    fn the_former_english_pack_reads_english_until_the_new_one_is_here() {
        let dir = std::env::temp_dir().join(format!("tinyasr-former-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let read = |lang| on_hand(&dir, pack_for(lang).unwrap()).file.name;
        assert_eq!(read("en"), "en.tzf");
        std::fs::write(dir.join("en-es-it-pt.tzf"), [0u8; 1]).unwrap();
        assert_eq!(read("en"), "en-es-it-pt.tzf");
        assert_eq!(read("fr"), "fr-de.tzf");
        std::fs::write(dir.join("en.tzf"), [0u8; 1]).unwrap();
        assert_eq!(read("en"), "en.tzf");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn downloaded_languages_are_listed_and_deleted_one_at_a_time() {
        let dir = std::env::temp_dir().join(format!("tinyasr-packs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("fr-de.tzf"), [0u8; 7]).unwrap();
        std::fs::write(dir.join("ja.tzf"), [0u8; 9]).unwrap();
        std::fs::write(dir.join("tinylid.bin"), [0u8; 3]).unwrap();
        std::fs::write(dir.join("zh.part"), [0u8; 3]).unwrap();
        let have: Vec<(&str, u64)> = installed_in(&dir).iter().map(|i| (i.file, i.bytes)).collect();
        assert_eq!(have, [("fr-de.tzf", 7), ("ja.tzf", 9)]);
        // Nothing but a published pack can be named.
        for stranger in ["tinylid.bin", "../fr-de.tzf", "", "."] {
            assert!(!delete_pack_in(&dir, stranger), "{stranger}");
        }
        assert!(delete_pack_in(&dir, "fr-de.tzf"));
        assert!(delete_pack_in(&dir, "fr-de.tzf"));
        assert_eq!(installed_in(&dir).len(), 1);
        assert!(dir.join("tinylid.bin").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_senders_language_tips_a_close_call_only() {
        let langs: Vec<String> = ["en", "nl", "other"].map(String::from).to_vec();
        let usual = [("nl".to_string(), 1.0)];
        assert_eq!(best(&langs, &[0.6, 0.3, 0.1], &[]).unwrap().0, "en");
        assert_eq!(best(&langs, &[0.6, 0.3, 0.1], &usual).unwrap().0, "nl");
        assert_eq!(best(&langs, &[0.98, 0.01, 0.01], &usual).unwrap().0, "en");
    }

    #[test]
    fn only_a_clear_recording_heard_without_a_lean_is_learnt_from() {
        let langs: Vec<String> = ["en", "nl", "other"].map(String::from).to_vec();
        let usual = [("nl".to_string(), 1.0)];
        assert_eq!(judge(&langs, &[0.9, 0.05, 0.05], &[], 4.0).unwrap().clear.unwrap().0, "en");
        assert!(judge(&langs, &[0.9, 0.05, 0.05], &[], 2.0).unwrap().clear.is_none());
        let leant = judge(&langs, &[0.6, 0.3, 0.1], &usual, 9.0).unwrap();
        assert_eq!(leant.language, "nl");
        assert!(leant.clear.is_none());
    }

    #[test]
    fn an_unspaced_sentence_is_timed_character_by_character() {
        let word = tinyasr::Word { text: "日本です。".into(), start: 1.0, end: 2.0, join: false };
        let got = sections(&[word], 1.0);
        let times: Vec<i64> = got[0].tokens.iter().map(|t| t.at).collect();
        assert_eq!(times, [1000, 1250, 1500, 1750]);
        let said: String = got[0].tokens.iter().map(|t| t.text.as_str()).collect();
        assert_eq!(said, got[0].text);
    }

    #[test]
    fn words_close_a_section_at_an_end_mark_or_a_pause() {
        let word = |text: &str, start: f32| tinyasr::Word { text: text.into(), start, end: start + 0.2, join: false };
        let got = sections(&[word("Hi.", 0.0), word("Home", 0.4), word("soon", 0.7), word("bye", 3.0)], 1.0);
        let text: Vec<&str> = got.iter().map(|s| s.text.trim()).collect();
        assert_eq!(text, ["Hi.", "Home soon", "bye"]);
        assert_eq!(got[1].at, 400);
    }
}
