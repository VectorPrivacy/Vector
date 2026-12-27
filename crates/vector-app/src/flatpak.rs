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
