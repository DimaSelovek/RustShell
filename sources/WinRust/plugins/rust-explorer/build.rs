fn main() {
    // This plugin is an rlib in RustShell. Its Windows unit tests create real list views
    // and need the same Common Controls v6 and DPI settings as the host executable.
    println!("cargo:rerun-if-changed=app.manifest");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
        let out = std::env::var_os("OUT_DIR").unwrap();
        let manifest = std::path::Path::new(&out).join("explorer-tests.manifest");
        std::fs::copy("app.manifest", &manifest).expect("app.manifest");
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!("cargo:rustc-link-arg=/MANIFESTINPUT:{}", manifest.display());
    }
}
