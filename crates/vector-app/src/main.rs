// A release build is a GUI app: no console window behind it.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    // Started by the setup file or by Apps & Features: install, repair or remove, then exit.
    #[cfg(windows)]
    {
        let argv: Vec<String> = std::env::args().skip(1).collect();
        if let Some(code) = vector_installer::setup::dispatch(&argv, Some(vector_app::setup_fonts())) {
            std::process::exit(code);
        }
    }
    vector_app::run();
}
