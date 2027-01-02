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
    // Started by polkit as root for a .deb or .rpm update: install it, then exit.
    #[cfg(target_os = "linux")]
    {
        let mut argv = std::env::args_os().skip(1);
        if argv.next().is_some_and(|a| a == vector_app::INSTALL_FLAG)
            && let Some(package) = argv.next()
        {
            std::process::exit(vector_app::install_as_root(package.as_ref()));
        }
    }
    vector_app::run();
}
