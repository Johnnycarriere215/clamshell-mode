//! Embeds the application icon, manifest and version information in the exe.
//!
//! A resource compiler (`rc.exe` from the Windows SDK) is used when one is
//! available; otherwise the build continues without the shell icon instead of
//! failing.

use std::path::{Path, PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=res/app.rc");
    println!("cargo:rerun-if-changed=res/app.manifest");
    println!("cargo:rerun-if-changed=assets/icon.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    if find_rc().is_none() {
        println!(
            "cargo:warning=rc.exe not found; building without the embedded icon and version info"
        );
        return;
    }

    // Bind the compiled resource to the binary explicitly: the default
    // `compile` only guesses the target binary name.
    match embed_resource::compile_for("res/app.rc", ["clamshell-mode"], embed_resource::NONE) {
        embed_resource::CompilationResult::Ok => {}
        embed_resource::CompilationResult::NotWindows => {}
        embed_resource::CompilationResult::NotAttempted(reason) => {
            println!("cargo:warning=icon resources skipped: {reason}");
        }
        embed_resource::CompilationResult::Failed(reason) => {
            panic!("resource compilation failed: {reason}");
        }
    }
}

/// Look for `rc.exe` on PATH and in the usual Windows SDK locations.
fn find_rc() -> Option<PathBuf> {
    if let Some(explicit) = std::env::var_os("RC_EXE") {
        let path = PathBuf::from(explicit);
        if path.is_file() {
            return Some(path);
        }
    }

    // PATH lookup
    if let Ok(paths) = std::env::var("PATH") {
        for dir in std::env::split_paths(&paths) {
            let candidate = dir.join("rc.exe");
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }

    // Windows Kits\<version>\bin\<version>\<arch>\rc.exe
    let roots = [
        r"C:\Program Files (x86)\Windows Kits\10\bin",
        r"C:\Program Files\Windows Kits\10\bin",
    ];
    let arch = if cfg!(target_pointer_width = "64") {
        "x64"
    } else {
        "x86"
    };
    for root in roots {
        let Ok(entries) = std::fs::read_dir(root) else {
            continue;
        };
        let mut versions: Vec<PathBuf> = entries
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.is_dir())
            .collect();
        versions.sort();
        versions.reverse();
        for version in versions {
            for candidate in [version.join(arch).join("rc.exe"), version.join("x64").join("rc.exe")]
            {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }
    let _ = Path::new("rc.exe");
    None
}
