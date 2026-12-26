// No console behind the window; the silent path reports through its exit code.
#![cfg_attr(windows, windows_subsystem = "windows")]

//! The setup window on its own, for working on it: on Linux it runs against a stand-in machine.

fn main() {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(vector_installer::setup::dispatch(&argv, None).unwrap_or_else(|| {
        let app = vector_installer::sys::dev_app();
        vector_installer::setup::run(&argv, app, None)
    }));
}
