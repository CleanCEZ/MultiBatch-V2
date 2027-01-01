//! 1. Finds every `src/options/*.rs` file and registers it in the menu.
//! 2. Embeds the icon and the Windows manifest.
//! 3. Adds the vendored Npcap SDK folder (vendor/npcap/x64) to the link search
//!    path if present, so the project builds without Npcap installed globally.
use std::{env, fs, path::Path};

fn main() {
    register_options();
    link_npcap_sdk();

    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=app.manifest");
        println!("cargo:rerun-if-changed=icon.ico");
        winresource::WindowsResource::new()
            .set_icon("icon.ico") // gets resource id 1, used in window.rs
            .set_manifest_file("app.manifest")
            .compile()
            .expect("failed to embed the icon and manifest");
    }
}

/// Add the vendored Npcap SDK (wpcap.lib, Packet.lib) to the linker search path
/// when it is present. If it is missing, the build falls back to the system SDK.
fn link_npcap_sdk() {
    let manifest = env::var("CARGO_MANIFEST_DIR").unwrap();
    let root = Path::new(&manifest);
    let lib_dir = root.join("vendor").join("npcap").join("x64");
    println!("cargo:rerun-if-changed=vendor/npcap");
    if lib_dir.join("wpcap.lib").exists() {
        println!("cargo:rustc-link-search=native={}", lib_dir.display());
        // windows-sys-style default paths are searched afterwards by the linker.
        println!("cargo:warning=Using vendored Npcap SDK from {}", lib_dir.display());
    } else {
        println!("cargo:warning=Npcap SDK not found in vendor/npcap/x64; falling back to system paths");
    }
}

fn register_options() {
    println!("cargo:rerun-if-changed=src/options");
    let dir = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("src/options");

    let mut names: Vec<String> = fs::read_dir(&dir)
        .expect("src/options is missing")
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .map(|path| path.file_stem().unwrap().to_string_lossy().into_owned())
        .filter(|name| !name.starts_with('_')) // `_template.rs` and friends are ignored
        .collect();
    names.sort();

    let mut mods = String::new();
    let mut list = String::from("pub const OPTIONS: &[MenuOption] = &[\n");
    for (i, name) in names.iter().enumerate() {
        let path = dir.join(format!("{name}.rs"));
        mods += &format!("#[path = {path:?}]\nmod option_{i};\n");
        list += &format!("    MenuOption {{ name: option_{i}::NAME, run: option_{i}::run }},\n");
    }
    list += "];\n";

    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("options.rs");
    fs::write(out, mods + &list).unwrap();
}
