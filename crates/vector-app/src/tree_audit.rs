//! The core's tree checks, run over this shell: tasks bound to their account, and times read
//! from Vector's clock rather than the device's.

use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn per_account_tasks_are_spawned_bound_to_their_account() {
    vector_core::spawn_audit::assert_all_spawns_bound(root(), &[]);
}

#[test]
fn shared_sources_spawn_bound_to_their_account() {
    vector_core::spawn_audit::assert_all_spawns_bound(&root().join("shared"), &[]);
}

#[test]
fn shared_sources_never_read_the_device_clock_unmarked() {
    let r = root();
    let found = vector_core::clock::device_clock_reads(r, &r.join("shared/src"));
    assert!(found.is_empty(), "use vector_core::clock, or mark the site `// device-clock: <why>`:\n  {}", found.join("\n  "));
}

#[test]
fn no_blocking_thread_reaches_an_account_off_its_task() {
    let r = root();
    let found = vector_core::spawn_audit::account_access_off_task(r, &r.join("src"));
    assert!(found.is_empty(), "use vector_core::db::blocking_bound:\n  {}", found.join("\n  "));
}

/// chrono's `now` as well as the core's patterns: the shell reads local dates through it.
#[test]
fn nothing_in_the_shell_reads_the_device_clock_unmarked() {
    let r = root();
    let mut found = vector_core::clock::device_clock_reads(r, &r.join("src"));
    found.extend(chrono_reads(&r.join("src")).into_iter().map(|(file, n)| format!("{}:{n}", file.strip_prefix(r).unwrap_or(&file).display())));
    assert!(
        found.is_empty(),
        "these read the device's clock: use vector_core::clock, or mark the site `// device-clock: <why>`:\n  {}",
        found.join("\n  ")
    );
}

fn chrono_reads(dir: &Path) -> Vec<(std::path::PathBuf, usize)> {
    let mut found = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") || path.ends_with("tree_audit.rs") {
                continue;
            }
            let Ok(src) = std::fs::read_to_string(&path) else { continue };
            let lines: Vec<&str> = src.lines().collect();
            let cut = lines.windows(2).position(|w| w[0].trim() == "#[cfg(test)]" && w[1].trim_start().starts_with("mod ")).unwrap_or(lines.len());
            for i in 0..cut {
                let l = lines[i];
                let reads = ["Utc::now(", "Local::now(", "Utc::now)", "Local::now)"].iter().any(|p| l.contains(p));
                if reads && !l.trim_start().starts_with("//") && !lines[i.saturating_sub(3)..=i].iter().any(|p| p.contains("device-clock:")) {
                    found.push((path.clone(), i + 1));
                }
            }
        }
    }
    found
}

/// `t::` functions take their values in alphabetical order, not the order the sentence reads, so
/// an argument named after a different parameter is almost always a swap. A site that means it
/// says `// t-args: <why>`.
#[test]
fn text_arguments_are_passed_in_parameter_order() {
    let r = root();
    let params: std::collections::HashMap<&str, &[&str]> = vector_i18n::PARAMS.iter().copied().collect();
    let mut found = Vec::new();
    let mut stack = vec![r.join("src")];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let Ok(src) = std::fs::read_to_string(&path) else { continue };
            for (at, _) in src.match_indices("t::") {
                let rest = &src[at + 3..];
                let name_len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).unwrap_or(0);
                let Some(names) = params.get(&rest[..name_len]) else { continue };
                if !rest[name_len..].starts_with('(') {
                    continue;
                }
                let line = src[..at].lines().count().max(1);
                let lines: Vec<&str> = src.lines().collect();
                if lines[line.saturating_sub(3)..line.min(lines.len())].iter().any(|l| l.contains("t-args:")) {
                    continue;
                }
                let args = call_args(&rest[name_len + 1..]);
                for (i, arg) in args.iter().enumerate().take(names.len()) {
                    let words = words_of(arg);
                    let own = words.iter().any(|w| w == names[i]);
                    if let Some(other) = names.iter().enumerate().find(|(j, n)| *j != i && words.iter().any(|w| w == *n)).map(|(_, n)| n) {
                        if !own {
                            found.push(format!(
                                "{}:{line} {}({}): `{arg}` is in `{}`'s place but names `{other}`", // i18n-exempt: developer error
                                path.strip_prefix(r).unwrap_or(&path).display(),
                                &rest[..name_len],
                                names.join(", "),
                                names[i]
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "t:: arguments look swapped (parameters are alphabetical):\n  {}", found.join("\n  "));
}

/// The top-level arguments of a call whose `(` has been passed.
fn call_args(s: &str) -> Vec<String> {
    let (mut depth, mut cur, mut out) = (0usize, String::new(), Vec::new());
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' if depth == 0 => {
                out.push(cur.trim().to_string());
                return out;
            }
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                out.push(std::mem::take(&mut cur).trim().to_string());
                continue;
            }
            _ => {}
        }
        cur.push(c);
    }
    out
}

/// Every identifier in `arg`, whole and split at `_`, lower-cased.
fn words_of(arg: &str) -> Vec<String> {
    let mut out = Vec::new();
    for id in arg.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')).filter(|s| !s.is_empty()) {
        let id = id.to_ascii_lowercase();
        out.extend(id.split('_').filter(|s| !s.is_empty()).map(str::to_string));
        out.push(id);
    }
    out
}
