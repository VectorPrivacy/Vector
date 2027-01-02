//! Running as a Flatpak: the sandbox hides the host's programs and its autostart folder.

/// Whether this copy runs inside a Flatpak sandbox.
pub fn sandboxed() -> bool {
    cfg!(target_os = "linux") && std::path::Path::new("/.flatpak-info").exists()
}

/// What the sandbox still withholds from the overlay over games outside Vector, as the
/// `flatpak override` switches that would grant it. A grant takes effect on the next start.
pub fn games_need() -> Vec<&'static str> {
    let mut need = Vec::new();
    if !sandboxed() {
        return need;
    }
    if std::env::var_os("DISPLAY").is_none() {
        need.push("--socket=x11");
    }
    if crate::steam::root().is_none() {
        need.extend(["--filesystem=~/.steam:ro", "--filesystem=~/.local/share/Steam:ro", "--filesystem=~/.var/app/com.valvesoftware.Steam:ro"]);
    }
    need
}

/// The command that grants `need`.
pub fn grant_command(need: &[&str]) -> String {
    format!("flatpak override --user {} io.vectorapp.Vector", need.join(" ")) // i18n-exempt: shell command
}

/// The branch this copy was installed from.
pub fn branch() -> Option<String> {
    if !sandboxed() {
        return None;
    }
    branch_of(&std::fs::read_to_string("/.flatpak-info").ok()?)
}

fn branch_of(info: &str) -> Option<String> {
    let instance = info.split("[Instance]").nth(1)?.split("\n[").next()?; // i18n-exempt: a file section
    instance.lines().find_map(|line| line.strip_prefix("branch=")).map(|b| b.trim().to_string())
}

/// Whether the installed branch settles the update channel: `stable` or `beta` from our repository.
pub fn beta_branch() -> Option<bool> {
    match branch()?.as_str() {
        "beta" => Some(true),
        "stable" => Some(false),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_branch_is_the_instances_own() {
        let info = "[Application]\nname=io.vectorapp.Vector\n\n[Instance]\ninstance-id=1\nbranch=beta\narch=x86_64\n\n[Context]\nshared=network;\n";
        assert_eq!(super::branch_of(info).as_deref(), Some("beta"));
        assert_eq!(super::branch_of("[Application]\nname=x\n"), None);
    }
}
