//! Running as a Flatpak: the sandbox hides the host's programs and its autostart folder.

/// Whether this copy runs inside a Flatpak sandbox.
pub fn sandboxed() -> bool {
    cfg!(target_os = "linux") && std::path::Path::new("/.flatpak-info").exists()
}
