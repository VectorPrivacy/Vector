//! Icon, version info, and a manifest asking for Common Controls 6, which the warning dialog needs.

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../assets/icon.ico");
    res.set("FileDescription", "Vector Setup");
    // The version of the Vector it carries, not this launcher's own.
    let app = std::fs::read_to_string("../../vector-app/Cargo.toml").expect("vector-app manifest");
    let version = app.lines().find_map(|l| l.strip_prefix("version = \"")).and_then(|v| v.strip_suffix('"')).expect("vector-app version");
    let mut n = version.split(['.', '-']).map(|p| p.parse::<u64>().unwrap_or(0)).chain(std::iter::repeat(0));
    let packed = (n.next().unwrap() << 48) | (n.next().unwrap() << 32) | (n.next().unwrap() << 16) | n.next().unwrap();
    res.set("FileVersion", version);
    res.set("ProductVersion", version);
    res.set_version_info(winresource::VersionInfo::FILEVERSION, packed);
    res.set_version_info(winresource::VersionInfo::PRODUCTVERSION, packed);
    println!("cargo:rerun-if-changed=../../vector-app/Cargo.toml");
    res.set("ProductName", "Vector");
    res.set("CompanyName", "Vector Privacy");
    res.set("LegalCopyright", "Copyright (C) 2026 Vector Privacy");
    res.set_manifest(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <dependency><dependentAssembly>
    <assemblyIdentity type="win32" name="Microsoft.Windows.Common-Controls" version="6.0.0.0" processorArchitecture="*" publicKeyToken="6595b64144ccf1df" language="*"/>
  </dependentAssembly></dependency>
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
    <requestedExecutionLevel level="asInvoker" uiAccess="false"/>
  </requestedPrivileges></security></trustInfo>
  <application xmlns="urn:schemas-microsoft-com:asm.v3"><windowsSettings>
    <dpiAwareness xmlns="http://schemas.microsoft.com/SMI/2016/WindowsSettings">PerMonitorV2</dpiAwareness>
  </windowsSettings></application>
</assembly>"#,
    );
    res.compile().expect("Windows resources");
}
