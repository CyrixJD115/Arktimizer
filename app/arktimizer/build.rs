//! Windows: embed the icon and version details into arktimizer.exe (Explorer, the taskbar and shortcuts show them).
//! Uses `winresource`, which also works when cross-compiling with mingw. Does nothing for other targets.

fn main() {
    println!("cargo:rerun-if-changed=../packaging/arktimizer.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../packaging/arktimizer.ico")
            .set("ProductName", "Arktimizer")
            .set("FileDescription", "Arktimizer: graphics tuning for ARK: Survival Ascended (unofficial)")
            .set("LegalCopyright", "GPL-3.0-only. Not affiliated with Studio Wildcard.");
        res.compile().expect("embedding the icon into arktimizer.exe");
    }
}
