//! Die GNU-Toolchain von rustup bringt keine Importbibliothek für `imm32` mit,
//! miniquad verlangt sie aber. Der Linker kann auch direkt gegen die DLL binden,
//! deshalb landet eine Kopie der System-DLL im Build-Ordner (nur zum Linken).
//!
//! Außerdem bekommt die EXE ihre Dateieigenschaften (Produktname, Fassung), sofern `windres` da ist.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let is_windows_gnu = env::var("CARGO_CFG_WINDOWS").is_ok()
        && env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("gnu");
    if !is_windows_gnu {
        return;
    }
    let out = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR fehlt"));
    describe(&out);
    let Ok(root) = env::var("SystemRoot") else { return };
    let source = PathBuf::from(root).join("System32").join("imm32.dll");
    if fs::copy(source, out.join("imm32.dll")).is_ok() {
        println!("cargo:rustc-link-search=native={}", out.display());
    }
}

/// Legt Produktname und Fassung aus `Cargo.toml` in die EXE. Ohne `windres` läuft das Spiel genauso.
fn describe(out: &Path) {
    let part = |name: &str| env::var(name).expect("von Cargo gesetzt");
    let version = part("CARGO_PKG_VERSION");
    let numbers = ["MAJOR", "MINOR", "PATCH"].map(|n| part(&format!("CARGO_PKG_VERSION_{n}"))).join(",") + ",0";
    let values = [
        ("ProductName", "Runner Cats"),
        ("FileDescription", "Runner Cats"),
        ("CompanyName", "mandexelvis"),
        ("LegalCopyright", "Copyright (c) 2026 mandexelvis, MIT License"),
        ("InternalName", "runner-cats"),
        ("OriginalFilename", "runner-cats.exe"),
        ("ProductVersion", &version),
        ("FileVersion", &version),
    ];
    let values: String = values.iter().map(|(name, value)| format!("VALUE \"{name}\", \"{value}\\0\"\n")).collect();
    // 0x40004: Windows, 0x1: Programm, 0407/04B0: Deutsch in Unicode
    let script = format!(
        "1 VERSIONINFO\nFILEVERSION {numbers}\nPRODUCTVERSION {numbers}\nFILEOS 0x40004\nFILETYPE 0x1\nBEGIN\n\
         BLOCK \"StringFileInfo\"\nBEGIN\nBLOCK \"040704B0\"\nBEGIN\n{values}END\nEND\n\
         BLOCK \"VarFileInfo\"\nBEGIN\nVALUE \"Translation\", 0x0407, 0x04B0\nEND\nEND\n"
    );
    let (source, object) = (out.join("version.rc"), out.join("version.o"));
    fs::write(&source, script).expect("version.rc nicht geschrieben");
    let done = Command::new("windres").arg(&source).arg("-O").arg("coff").arg("-o").arg(&object).status();
    if done.is_ok_and(|s| s.success()) {
        println!("cargo:rustc-link-arg-bins={}", object.display());
    } else {
        println!("cargo:warning=windres fehlt, die EXE bleibt ohne Dateieigenschaften");
    }
}
