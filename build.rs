use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico = manifest_dir.join("assets").join("icons").join("icon.ico");
    if !ico.is_file() {
        return;
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("app_icon.rc");
    let ico_escaped = ico.to_string_lossy().replace('\\', "\\\\");
    // Embed ONLY the application icon (no duplicate manifest) so MinGW/MSVC link cleanly.
    let rc_content = format!("1 ICON \"{ico_escaped}\"\n");
    if fs::write(&rc_path, rc_content).is_err() {
        return;
    }

    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    if target_env == "gnu" {
        let obj_path = out_dir.join("app_icon.o");
        let status = Command::new("windres")
            .args([
                "-i",
                &rc_path.to_string_lossy(),
                "-o",
                &obj_path.to_string_lossy(),
                "-O",
                "coff",
            ])
            .status();
        if let Ok(s) = status {
            if s.success() && obj_path.is_file() {
                println!("cargo:rustc-link-arg={}", obj_path.display());
            }
        }
    } else if target_env == "msvc" {
        let res_path = out_dir.join("app_icon.res");
        let status = Command::new("rc.exe")
            .args([
                "/nologo",
                &format!("/fo{}", res_path.display()),
                &rc_path.to_string_lossy(),
            ])
            .status();
        if let Ok(s) = status {
            if s.success() && res_path.is_file() {
                println!("cargo:rustc-link-arg={}", res_path.display());
            }
        }
    }
}
