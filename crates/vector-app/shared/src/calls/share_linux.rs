//! A shared screen's sound on Linux: a PipeWire recorder that connects to nothing by itself,
//! linked by hand to the output of exactly the programs being shared. This process is never
//! one of them, so the call's voices can't come back round.

use crate::calls::media::ShareInput;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vector_core::calls::share::ShareSource;

const RECORDER: &str = "vector-share";
/// How soon a program that starts making sound is heard.
const RELINK: Duration = Duration::from_secs(1);

struct Running {
    recorder: Child,
    stop: Arc<AtomicBool>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

pub fn available() -> bool {
    let path = std::env::var_os("PATH").unwrap_or_default();
    ["pw-record", "pw-link", "pw-dump"].iter().all(|tool| std::env::split_paths(&path).any(|d| d.join(tool).is_file()))
}

pub fn permitted() -> bool {
    true
}

pub async fn start(share: Arc<ShareInput>, source: ShareSource) -> Result<(), String> {
    stop().await;
    tokio::task::spawn_blocking(move || start_sync(share, source)).await.map_err(|e| e.to_string())?
}

pub async fn stop() {
    let running = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).take();
    let Some(mut running) = running else { return };
    running.stop.store(true, Ordering::Release);
    let _ = running.recorder.kill();
    let _ = running.recorder.wait();
}

fn start_sync(share: Arc<ShareInput>, source: ShareSource) -> Result<(), String> {
    let me = std::process::id();
    let wanted = match source {
        ShareSource::System => None,
        ShareSource::Window { pid, .. } if pid != 0 && pid != me => Some(pid),
        ShareSource::Window { .. } => return Err("That window's sound can't be shared".into()),
    };
    static CAPTURES: AtomicU32 = AtomicU32::new(0);
    let name = format!("{RECORDER}-{me}-{}", CAPTURES.fetch_add(1, Ordering::Relaxed));
    let props = format!("{{ node.name={name} node.autoconnect=false media.name=\"Screen share\" }}");
    let mut cmd = Command::new("pw-record");
    // Without --raw, newer releases wrap standard output in a sound file header.
    if Command::new("pw-record").arg("--help").output().is_ok_and(|o| [o.stdout, o.stderr].concat().windows(5).any(|w| w == b"--raw")) {
        cmd.arg("--raw");
    }
    let mut recorder = cmd
        .args(["--target", "0", "--rate", "48000", "--channels", "2", "--format", "f32", "--latency", "20ms", "-P", &props, "-"])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| e.to_string())?;
    let out = recorder.stdout.take().ok_or("no recorder output")?;
    let began = Instant::now();
    while !link(&name, me, wanted).is_some_and(|ready| ready) {
        if began.elapsed() > Duration::from_secs(3) || !matches!(recorder.try_wait(), Ok(None)) {
            let _ = recorder.kill();
            let _ = recorder.wait();
            return Err("Sound capture did not start".into());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let stop = Arc::new(AtomicBool::new(false));
    share.active.store(true, Ordering::Relaxed);
    let reading = (Arc::clone(&share), Arc::clone(&stop));
    std::thread::Builder::new()
        .name("calls-share-read".into())
        .spawn(move || read(out, &reading.0, &reading.1))
        .map_err(|e| e.to_string())?;
    let flag = Arc::clone(&stop);
    std::thread::Builder::new()
        .name("calls-share-link".into())
        .spawn(move || {
            while !flag.load(Ordering::Acquire) {
                link(&name, me, wanted);
                std::thread::sleep(RELINK);
            }
        })
        .map_err(|e| e.to_string())?;
    *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Running { recorder, stop });
    Ok(())
}

fn read(mut out: impl Read, share: &ShareInput, stop: &AtomicBool) {
    let mut bytes = [0u8; 7680];
    let mut held = 0;
    let mut samples = Vec::with_capacity(bytes.len() / 4);
    while !stop.load(Ordering::Acquire) {
        let n = match out.read(&mut bytes[held..]) {
            Ok(0) | Err(_) => break,
            Ok(n) => held + n,
        };
        // Whole stereo frames only, or the channels swap over.
        let whole = n - n % 8;
        samples.clear();
        samples.extend(bytes[..whole].chunks_exact(4).map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]])));
        share.push(48_000, 2, &samples);
        bytes.copy_within(whole..n, 0);
        held = n - whole;
    }
}

/// `root` and every process it started.
fn family(root: u32) -> HashSet<u32> {
    let parents: Vec<(u32, u32)> = std::fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .filter_map(|e| {
            let pid: u32 = e.ok()?.file_name().to_str()?.parse().ok()?;
            let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
            let ppid = stat.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse().ok()?;
            Some((pid, ppid))
        })
        .collect();
    descendants(root, &parents)
}

fn descendants(root: u32, parents: &[(u32, u32)]) -> HashSet<u32> {
    let mut all = HashSet::from([root]);
    loop {
        let before = all.len();
        let children: Vec<u32> = parents.iter().filter(|(_, p)| all.contains(p)).map(|(c, _)| *c).collect();
        all.extend(children);
        if all.len() == before {
            return all;
        }
    }
}

/// Links what should be heard and isn't yet. None without a readable graph; false until the
/// recorder has its inputs.
fn link(recorder: &str, me: u32, wanted: Option<u32>) -> Option<bool> {
    let dump = Command::new("pw-dump").stderr(Stdio::null()).output().ok()?;
    let graph: serde_json::Value = serde_json::from_slice(&dump.stdout).ok()?;
    let ours = family(me);
    let target = wanted.map(family);
    let (pairs, ready) = plan(&graph, recorder, &|pid| !ours.contains(&pid) && target.as_ref().is_none_or(|t| t.contains(&pid)));
    for (from, to) in pairs {
        let _ = Command::new("pw-link").args([from.to_string(), to.to_string()]).stdout(Stdio::null()).stderr(Stdio::null()).status();
    }
    Some(ready)
}

/// The (output port, recorder port) links still missing, and whether the recorder is there.
fn plan(graph: &serde_json::Value, recorder: &str, heard: &dyn Fn(u32) -> bool) -> (Vec<(u64, u64)>, bool) {
    let objects = graph.as_array().map(Vec::as_slice).unwrap_or_default();
    let of = |kind: &'static str| objects.iter().filter(move |o| o["type"].as_str().is_some_and(|t| t.ends_with(kind)));
    let number = |v: &serde_json::Value| v.as_u64().or_else(|| v.as_str()?.parse().ok());
    let clients: HashMap<u64, u32> = of(":Client")
        .filter_map(|c| Some((c["id"].as_u64()?, number(&c["info"]["props"]["application.process.id"])? as u32)))
        .collect();
    let mut input = None;
    let mut sources = HashSet::new();
    for node in of(":Node") {
        let (Some(id), props) = (node["id"].as_u64(), &node["info"]["props"]) else { continue };
        if props["node.name"] == recorder {
            input = Some(id);
        } else if props["media.class"] == "Stream/Output/Audio" {
            // A stream nobody can be named for stays out: it could be our own.
            let pid = number(&props["application.process.id"]).map(|p| p as u32).or_else(|| clients.get(&number(&props["client.id"])?).copied());
            if pid.is_some_and(heard) {
                sources.insert(id);
            }
        }
    }
    let (mut outs, mut ins) = (Vec::new(), Vec::new());
    for port in of(":Port") {
        let (info, props) = (&port["info"], &port["info"]["props"]);
        let (Some(id), Some(node)) = (port["id"].as_u64(), number(&props["node.id"])) else { continue };
        let channel = props["audio.channel"].as_str().unwrap_or("");
        match info["direction"].as_str() {
            Some("output") if sources.contains(&node) => outs.push((id, channel)),
            Some("input") if Some(node) == input => ins.push((id, channel)),
            _ => {}
        }
    }
    let linked: HashSet<(u64, u64)> = of(":Link")
        .filter_map(|l| Some((number(&l["info"]["output-port-id"])?, number(&l["info"]["input-port-id"])?)))
        .collect();
    let mut missing = Vec::new();
    for &(from, channel) in &outs {
        for &(to, side) in &ins {
            // Sides to their own side; centre and mono to both; surrounds folded by their side.
            let fits = match channel.chars().last() {
                Some('L') => side == "FL",
                Some('R') => side == "FR",
                _ => channel != "LFE",
            };
            if fits && !linked.contains(&(from, to)) {
                missing.push((from, to));
            }
        }
    }
    (missing, !ins.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn links_only_the_programs_heard_and_never_an_unnamed_stream() {
        let node = |id: u64, class: &str, name: &str, client: u64| json!({"id": id, "type": "PipeWire:Interface:Node", "info": {"props": {"media.class": class, "node.name": name, "client.id": client}}});
        let port = |id: u64, node: u64, dir: &str, ch: &str| json!({"id": id, "type": "PipeWire:Interface:Port", "info": {"direction": dir, "props": {"node.id": node, "audio.channel": ch}}});
        let client = |id: u64, pid: u32| json!({"id": id, "type": "PipeWire:Interface:Client", "info": {"props": {"application.process.id": pid}}});
        let graph = json!([
            client(1, 100), client(2, 200),
            node(10, "Stream/Output/Audio", "game", 1),
            node(11, "Stream/Output/Audio", "us", 2),
            node(12, "Stream/Output/Audio", "nameless", 9),
            node(13, "Stream/Input/Audio", "rec", 3),
            port(20, 10, "output", "FL"), port(21, 10, "output", "FR"), port(22, 10, "output", "LFE"),
            port(23, 11, "output", "FL"), port(24, 12, "output", "MONO"),
            port(30, 13, "input", "FL"), port(31, 13, "input", "FR"),
            json!({"id": 40, "type": "PipeWire:Interface:Link", "info": {"output-port-id": 20, "input-port-id": 30}}),
        ]);
        assert_eq!(plan(&graph, "rec", &|pid| pid != 200), (vec![(21, 31)], true));
        assert_eq!(descendants(5, &[(6, 5), (7, 6), (8, 1)]), HashSet::from([5, 6, 7]));
    }
}
