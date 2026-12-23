use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

fn find_windows_sdk_tool(tool: &str) -> Option<PathBuf> {
    if let Ok(output) = Command::new("where.exe").arg(tool).output() {
        if output.status.success() {
            if let Some(first) = String::from_utf8_lossy(&output.stdout).lines().next() {
                let p = PathBuf::from(first.trim());
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }

    let kits_bin = PathBuf::from(r"C:\Program Files (x86)\Windows Kits\10\bin");
    if let Ok(entries) = fs::read_dir(&kits_bin) {
        let mut versions: Vec<_> = entries
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();
        versions.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        for entry in versions {
            let candidate = entry.path().join("x64").join(tool);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    None
}

fn main() {
    println!("cargo:rerun-if-changed=assets/icons/icon.ico");
    println!("cargo:rerun-if-changed=build.rs");

    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let ico = manifest_dir.join("assets").join("icons").join("icon.ico");
    if !ico.is_file() {
        panic!("Missing application icon at {}", ico.display());
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let rc_path = out_dir.join("app_icon.rc");
    let ico_escaped = ico.to_string_lossy().replace('\\', "\\\\");
    // Embed ONLY the application icon (no duplicate manifest) so MinGW/MSVC link cleanly.
    let rc_content = format!("1 ICON \"{ico_escaped}\"\n");
    fs::write(&rc_path, rc_content)
        .unwrap_or_else(|e| panic!("Failed to write {}: {e}", rc_path.display()));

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
            .status()
            .unwrap_or_else(|e| panic!("Failed to run windres to embed app icon: {e}"));
        if !status.success() || !obj_path.is_file() {
            panic!("windres failed to compile {}", rc_path.display());
        }
        println!("cargo:rustc-link-arg={}", obj_path.display());
    } else if target_env == "msvc" {
        let res_path = out_dir.join("app_icon.res");
        let status = if let Some(rc_exe) = find_windows_sdk_tool("rc.exe") {
            Command::new(&rc_exe)
                .args([
                    "/nologo",
                    &format!("/fo{}", res_path.display()),
                    &rc_path.to_string_lossy(),
                ])
                .status()
                .unwrap_or_else(|e| panic!("Failed to run {}: {e}", rc_exe.display()))
        } else if let Some(llvm_rc) = find_windows_sdk_tool("llvm-rc.exe") {
            Command::new(&llvm_rc)
                .args([
                    "/FO",
                    &res_path.to_string_lossy(),
                    "--",
                    &rc_path.to_string_lossy(),
                ])
                .status()
                .unwrap_or_else(|e| panic!("Failed to run {}: {e}", llvm_rc.display()))
        } else {
            panic!(
                "Could not find rc.exe (Windows SDK) or llvm-rc.exe to embed {}",
                ico.display()
            );
        };
        if !status.success() || !res_path.is_file() {
            panic!("Resource compiler failed to compile {}", rc_path.display());
        }
        println!("cargo:rustc-link-arg={}", res_path.display());
    }
}
