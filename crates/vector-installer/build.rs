//! The exe's icon and version info. gpui_platform embeds the manifest (asInvoker, PerMonitorV2).

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("assets/icon.ico");
    res.set("FileDescription", "Vector Setup");
    res.set("ProductName", "Vector");
    res.set("CompanyName", "vectorapp");
    res.compile().expect("Windows resources");
}
