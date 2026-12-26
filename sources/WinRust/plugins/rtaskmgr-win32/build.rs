fn main() {
    // Unit tests link their own executable. RustShell itself supplies its own manifest.
    println!("cargo:rerun-if-changed=app.manifest");
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{dir}/app.manifest");
}
