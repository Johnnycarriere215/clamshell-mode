//! Per-user install and uninstall.
//!
//! Installs into `%LOCALAPPDATA%\Programs\ClamShell Mode`, adds a Start menu
//! shortcut (so it shows up in the Windows app launcher) and registers an
//! entry in Settings → Apps so it can be removed like any other program.
//! No administrator rights are needed.

use std::path::{Path, PathBuf};

use windows::core::{Interface, HSTRING, IUnknown};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER,
    COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

pub const APP_NAME: &str = "ClamShell Mode";
pub const VERSION: &str = "1.0.0";
const EXE_NAME: &str = "clamshell-mode.exe";
const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\ClamShellMode";

pub struct Report {
    pub exe: PathBuf,
    pub shortcut: PathBuf,
    pub copied: bool,
}

pub fn install_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Programs").join(APP_NAME)
}

pub fn installed_exe() -> PathBuf {
    install_dir().join(EXE_NAME)
}

pub fn start_menu_shortcut() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("Microsoft\\Windows\\Start Menu\\Programs")
        .join(format!("{APP_NAME}.lnk"))
}

pub fn is_installed() -> bool {
    installed_exe().is_file() && start_menu_shortcut().is_file()
}

pub fn install() -> Result<Report, String> {
    let source = std::env::current_exe().map_err(|e| format!("Could not locate the executable: {e}"))?;
    let dir = install_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Could not create {}: {e}", dir.display()))?;

    let target = installed_exe();
    let same_file = source
        .canonicalize()
        .ok()
        .zip(target.canonicalize().ok())
        .map(|(a, b)| a == b)
        .unwrap_or(false);

    let mut copied = false;
    if !same_file {
        std::fs::copy(&source, &target).map_err(|e| {
            format!(
                "Could not copy the executable to {}.\n\n{e}\n\n\
                 If ClamShell Mode is running, quit it from the tray first.",
                target.display()
            )
        })?;
        copied = true;
    }

    let lnk = start_menu_shortcut();
    if let Some(parent) = lnk.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    create_shortcut(&lnk, &target, &dir)?;
    write_uninstall_entry(&target, &dir)?;

    // Keep an existing autostart entry pointing at the installed copy.
    if crate::win::autostart_enabled() {
        let _ = crate::win::set_autostart_for(&target);
    }

    notify_shell();
    Ok(Report {
        exe: target,
        shortcut: lnk,
        copied,
    })
}

pub fn uninstall() -> Result<(), String> {
    let lnk = start_menu_shortcut();
    if lnk.exists() {
        std::fs::remove_file(&lnk)
            .map_err(|e| format!("Could not remove {}: {e}", lnk.display()))?;
    }

    if let Ok(root) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER)
        .open_subkey_with_flags(
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            winreg::enums::KEY_WRITE,
        )
    {
        let _ = root.delete_subkey_all("ClamShellMode");
    }
    crate::win::remove_autostart();

    let dir = install_dir();
    let running_from_install = std::env::current_exe()
        .ok()
        .map(|p| p.starts_with(&dir))
        .unwrap_or(false);
    if running_from_install {
        // A running executable cannot delete itself: let cmd do it after exit.
        schedule_dir_removal(&dir);
    } else {
        let _ = std::fs::remove_dir_all(&dir);
    }

    notify_shell();
    Ok(())
}

fn create_shortcut(lnk: &Path, exe: &Path, workdir: &Path) -> Result<(), String> {
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let result = (|| -> Result<(), String> {
            let link: IShellLinkW = CoCreateInstance(
                &ShellLink,
                None::<&IUnknown>,
                CLSCTX_INPROC_SERVER,
            )
            .map_err(|e| format!("Could not create the Start menu shortcut: {e}"))?;

            let exe_w = HSTRING::from(exe.to_string_lossy().to_string());
            link.SetPath(&exe_w)
                .map_err(|e| format!("SetPath failed: {e}"))?;
            link.SetWorkingDirectory(&HSTRING::from(workdir.to_string_lossy().to_string()))
                .map_err(|e| format!("SetWorkingDirectory failed: {e}"))?;
            link.SetDescription(&HSTRING::from(
                "Clamshell & stealth display controller",
            ))
            .map_err(|e| format!("SetDescription failed: {e}"))?;
            link.SetIconLocation(&exe_w, 0)
                .map_err(|e| format!("SetIconLocation failed: {e}"))?;

            let persist: IPersistFile = link
                .cast()
                .map_err(|e| format!("Could not persist the shortcut: {e}"))?;
            persist
                .Save(&HSTRING::from(lnk.to_string_lossy().to_string()), true)
                .map_err(|e| format!("Could not write {}: {e}", lnk.display()))?;
            Ok(())
        })();
        if initialized {
            CoUninitialize();
        }
        result
    }
}

fn write_uninstall_entry(exe: &Path, dir: &Path) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;

    let key = RegKey::predef(HKEY_CURRENT_USER)
        .create_subkey_with_flags(UNINSTALL_KEY, KEY_WRITE)
        .map_err(|e| format!("Could not register the uninstaller: {e}"))?
        .0;

    let size_kb = std::fs::metadata(exe).map(|m| m.len() / 1024).unwrap_or(0) as u32;
    let entries: [(&str, String); 8] = [
        ("DisplayName", APP_NAME.to_string()),
        ("DisplayVersion", VERSION.to_string()),
        ("Publisher", APP_NAME.to_string()),
        ("DisplayIcon", format!("{},0", exe.display())),
        ("InstallLocation", dir.display().to_string()),
        (
            "UninstallString",
            format!("\"{}\" --uninstall", exe.display()),
        ),
        ("HelpLink", "https://github.com/".to_string()),
        ("URLInfoAbout", "https://github.com/".to_string()),
    ];
    for (name, value) in entries {
        key.set_value(name, &value)
            .map_err(|e| format!("Could not write {name}: {e}"))?;
    }
    key.set_value("NoModify", &1u32).ok();
    key.set_value("NoRepair", &1u32).ok();
    key.set_value("EstimatedSize", &size_kb).ok();
    Ok(())
}

fn schedule_dir_removal(dir: &Path) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const DETACHED_PROCESS: u32 = 0x0000_0008;
    let _ = std::process::Command::new("cmd.exe")
        .args([
            "/C",
            &format!("ping -n 3 127.0.0.1 >nul & rmdir /s /q \"{}\"", dir.display()),
        ])
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn();
}

/// Tell Explorer that shortcuts changed so the app list refreshes immediately.
fn notify_shell() {
    use windows::Win32::UI::Shell::{SHChangeNotify, SHCNE_ASSOCCHANGED, SHCNF_IDLIST};
    unsafe {
        SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None);
    }
}
