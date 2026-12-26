//! Die GNU-Toolchain von rustup bringt keine Importbibliothek für `imm32` mit,
//! miniquad verlangt sie aber. Der Linker kann auch direkt gegen die DLL binden,
//! deshalb landet eine Kopie der System-DLL im Build-Ordner (nur zum Linken).

use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let is_windows_gnu = env::var("CARGO_CFG_WINDOWS").is_ok()
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    if !is_windows_gnu {
        return;
    }
    let Ok(root) = env::var("SystemRoot") else { return };
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR fehlt"));
    let source = PathBuf::from(root).join("System32").join("imm32.dll");
    if fs::copy(source, out.join("imm32.dll")).is_ok() {
        println!("cargo:rustc-link-search=native={}", out.display());
    }
}
