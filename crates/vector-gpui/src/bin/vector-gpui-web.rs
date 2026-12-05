//! Vector Web on GPUI: `web/build.sh` builds this for wasm32 and the page in `web/www` runs it.

fn main() {
    #[cfg(target_family = "wasm")]
    vector_gpui::run_web(include_bytes!("../../reference/fixtures.json"));
}
