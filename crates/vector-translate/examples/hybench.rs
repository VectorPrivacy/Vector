//! `hybench <model.gguf> <corpus> <device>... `: how fast Hy loads and translates chat lines on
//! each device (`gpu`, or `cpu:<threads>`), and what it said, for comparing builds.
//!
//! Corpus lines are `lang<TAB>class<TAB>text` or `lang|class|text`. `LINES` caps how many are
//! translated (48), `OUT` names a file for the translations.

use std::io::Write as _;
use std::path::Path;
use std::time::Instant;

use vector_translate::hy::{Device, Hy};

const LONG: &[&str] = &[
    "Ich habe gestern endlich den neuen Server aufgesetzt. Am Anfang lief gar nichts, weil die Firewall alle Verbindungen blockiert hat, aber nach zwei Stunden Fehlersuche läuft jetzt alles stabil. Wenn du magst, kann ich dir heute Abend zeigen, wie das funktioniert, dann musst du nicht alles selbst herausfinden.",
    "No sé si te lo conté, pero el mes que viene me mudo a otra ciudad. Encontré un piso pequeño cerca del trabajo, así que ya no tendré que pasar dos horas al día en el tren. Lo único que me da pena es dejar a los vecinos, que siempre nos han ayudado mucho.",
];

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [model, corpus, devices @ ..] = args.as_slice() else {
        return eprintln!("hybench <model.gguf> <corpus> <gpu|cpu:N>...");
    };
    let cap: usize = std::env::var("LINES").ok().and_then(|v| v.parse().ok()).unwrap_or(48);
    let text = std::fs::read_to_string(corpus).expect("corpus");
    let all: Vec<(&str, String)> = text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let mut f = l.splitn(3, ['\t', '|']);
            let (lang, class, text) = (f.next()?, f.next()?, f.next()?);
            (lang != "-" && !lang.contains('@') && ["tiny", "short", "abbr", "slang", "chat"].contains(&class)).then(|| (lang, text.replace("\\n", "\n")))
        })
        .collect();
    let lines: Vec<&(&str, String)> = all.iter().step_by((all.len() / cap).max(1)).take(cap).collect();
    let mut out = std::env::var_os("OUT").map(|p| std::fs::File::create(p).expect("out"));
    for name in devices {
        let device = match name.split_once(':') {
            Some(("cpu", n)) => Device::Cpu { threads: n.parse().expect("threads") },
            _ => Device::Gpu,
        };
        let t = Instant::now();
        let mut hy = match Hy::load(Path::new(model), device) {
            Ok(hy) => hy,
            Err(e) => {
                println!("{name}: {e}");
                continue;
            }
        };
        let load = t.elapsed().as_secs_f64() * 1e3;
        let ran = hy.model().device;
        let rate = hy.calibrate().expect("calibrate");
        // The first line pays for what later ones reuse.
        let _ = hy.translate("de", "en", "hallo");
        let mut ms = Vec::new();
        let (mut prompt, mut made, mut prefill, mut decode) = (0, 0, 0., 0.);
        for (i, (lang, line)) in lines.iter().enumerate() {
            let to = if *lang != "en" { "en" } else if i % 2 == 0 { "de" } else { "ja" };
            let t = Instant::now();
            let said = match hy.translate(lang, to, line) {
                Ok((said, timing)) => {
                    prompt += timing.prompt_tokens;
                    made += timing.out_tokens;
                    prefill += timing.prefill_ms;
                    decode += timing.decode_ms;
                    said
                }
                Err(e) => format!("!{e}"),
            };
            ms.push(t.elapsed().as_secs_f64() * 1e3);
            if let Some(f) = out.as_mut() {
                writeln!(f, "{lang}>{to}\t{}\t{}", line.replace('\n', " "), said.replace('\n', " ")).expect("write");
            }
        }
        let total: f64 = ms.iter().sum();
        ms.sort_by(f64::total_cmp);
        let at = |q: f64| ms.get(((ms.len() - 1) as f64 * q) as usize).copied().unwrap_or(0.);
        let (mut long_made, mut long_ms, mut long_prompt, mut long_prefill) = (0, 0., 0, 0.);
        for (lang, text) in ["de", "es"].iter().zip(LONG) {
            let (said, timing) = hy.translate(lang, "en", text).expect("long");
            long_made += timing.out_tokens;
            long_ms += timing.decode_ms;
            long_prompt += timing.prompt_tokens;
            long_prefill += timing.prefill_ms;
            if let Some(f) = out.as_mut() {
                writeln!(f, "{lang}>en\tlong\t{}", said.replace('\n', " ")).expect("write");
            }
        }
        println!(
            "{name} ran {ran:?}: load {load:.0} ms, calibrate {rate:.1} tok/s | {} lines {total:.0} ms, median {:.0}, p90 {:.0}, prompt {prompt} tok {prefill:.0} ms, out {made} tok {decode:.0} ms | long {long_prompt} prompt tok {long_prefill:.0} ms, {long_made} out tok at {:.1} tok/s",
            ms.len(),
            at(0.5),
            at(0.9),
            long_made as f64 / long_ms.max(1e-9) * 1e3,
        );
    }
}
