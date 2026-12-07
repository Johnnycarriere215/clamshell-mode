//! Small Win32 helpers: single instance guard, window discovery, placement,
//! native window chrome, registry autostart and a console self-test.

use windows::core::{w, BOOL, HSTRING};
use windows::Win32::Foundation::{
    CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HWND, LPARAM,
};
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetCursorPos, GetWindowTextW, GetWindowThreadProcessId,
    MessageBoxW, SetForegroundWindow, SetWindowPos, ShowWindow, MB_ICONINFORMATION,
    MB_OK, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_RESTORE, SW_SHOW,
};

/// Returns false when another instance already owns the mutex.
pub fn acquire_single_instance() -> bool {
    let handle = unsafe {
        CreateMutexW(
            None,
            true,
            w!("Global\\ClamShellMode.SingleInstance"),
        )
    };
    match handle {
        Ok(h) => {
            if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
                let _ = unsafe { CloseHandle(h) };
                false
            } else {
                // The handle is deliberately kept open for the process
                // lifetime; Windows releases the mutex when we exit.
                let _ = h;
                true
            }
        }
        Err(_) => true,
    }
}

pub fn message_box(text: &str, title: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            &HSTRING::from(title),
            MB_OK | MB_ICONINFORMATION,
        );
    }
}

unsafe extern "system" fn find_window_proc(hwnd: HWND, data: LPARAM) -> BOOL {
    let out = &mut *(data.0 as *mut isize);
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    if pid != std::process::id() {
        return BOOL(1);
    }
    // winit 0.30 registers its window as "Window Class", so match on the title
    // (the process-id check above already scopes us to our own windows).
    let mut title_buf = [0u16; 256];
    let title_len = unsafe { GetWindowTextW(hwnd, &mut title_buf) };
    if title_len <= 0 {
        return BOOL(1);
    }
    let title = String::from_utf16_lossy(&title_buf[..title_len as usize]);
    if !title.contains("ClamShell") {
        return BOOL(1);
    }
    *out = hwnd.0 as isize;
    BOOL(0) // stop enumerating
}

/// Locate this process' main application window (winit's window).
pub fn find_main_hwnd() -> Option<HWND> {
    let mut found: isize = 0;
    unsafe {
        let _ = EnumWindows(Some(find_window_proc), LPARAM(&mut found as *mut isize as isize));
    }
    if found == 0 {
        None
    } else {
        Some(HWND(found as *mut core::ffi::c_void))
    }
}

/// DPI scale factor of the window (1.0 at 100%).
pub fn dpi_scale(hwnd: HWND) -> f32 {
    let dpi = unsafe { windows::Win32::UI::HiDpi::GetDpiForWindow(hwnd) };
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

/// Is the window currently maximized (snapped to the work area)?
pub fn is_zoomed(hwnd: HWND) -> bool {
    unsafe { windows::Win32::UI::WindowsAndMessaging::IsZoomed(hwnd).as_bool() }
}

/// Undo an accidental maximize and re-apply our own window size.
pub fn restore_window(hwnd: HWND, logical_w: i32, logical_h: i32) {
    unsafe {
        let _ = ShowWindow(hwnd, SW_RESTORE);
    }
    place_and_show(hwnd, logical_w, logical_h, 0.30);
}

fn place_and_show(hwnd: HWND, logical_w: i32, logical_h: i32, y_bias: f32) {
    let scale = dpi_scale(hwnd);
    let w = (logical_w as f32 * scale).round() as i32;
    let h = (logical_h as f32 * scale).round() as i32;
    let (mx, my, mw, mh) = monitor_under_cursor();
    let x = mx + ((mw - w) as f32 / 2.0).round() as i32;
    let y = my + ((mh - h).max(0) as f32 * y_bias).round() as i32;
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            None,
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

/// Size, centre on the cursor monitor and show the quick-action popup.
pub fn show_popup(logical_w: i32, logical_h: i32) {
    if let Some(hwnd) = find_main_hwnd() {
        place_and_show(hwnd, logical_w, logical_h, 0.42);
    }
}

/// Size, centre and show the settings dashboard.
pub fn show_dashboard(logical_w: i32, logical_h: i32) {
    if let Some(hwnd) = find_main_hwnd() {
        place_and_show(hwnd, logical_w, logical_h, 0.30);
    }
}

/// Open the classic Windows power options dialog.
pub fn open_power_settings() {
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            &HSTRING::from("powercfg.cpl"),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

/// Native dark chrome: rounded corners + immersive dark frame.
pub fn tune_window_chrome(hwnd: HWND) {
    use windows::Win32::Graphics::Dwm::{
        DwmSetWindowAttribute, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
        DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE,
    };
    // DWMWCP_ROUND == 2, DWMWA_USE_IMMERSIVE_DARK_MODE expects a BOOL-like i32.
    let round: i32 = 2;
    let dark: i32 = 1;
    // Windows paints a 1px system-coloured frame around every window. On a light
    // desktop that is a white outline against our dark UI, so drop it entirely
    // (and fall back to our own border colour on builds without support).
    let no_border: u32 = DWMWA_COLOR_NONE;
    let our_border: u32 = 0x002E_2E2E; // COLORREF (0x00BBGGRR) of #2E2E2E
    let size = std::mem::size_of::<u32>() as u32;
    unsafe {
        let attempt = DwmSetWindowAttribute(
            hwnd,
            DWMWA_BORDER_COLOR,
            &no_border as *const _ as *const core::ffi::c_void,
            size,
        );
        if attempt.is_err() {
            let _ = DwmSetWindowAttribute(
                hwnd,
                DWMWA_BORDER_COLOR,
                &our_border as *const _ as *const core::ffi::c_void,
                size,
            );
        }
    }
    unsafe {
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            &round as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &dark as *const _ as *const core::ffi::c_void,
            std::mem::size_of::<i32>() as u32,
        );
    }
}

/// (x, y, width, height) of the monitor containing the mouse cursor.
pub fn monitor_under_cursor() -> (i32, i32, i32, i32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
    };
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
        let monitor = MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST);
        let mut info = MONITORINFO::default();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let r = info.rcMonitor;
            return (r.left, r.top, r.right - r.left, r.bottom - r.top);
        }
    }
    (0, 0, 1920, 1080)
}

// ---------------------------------------------------------------------------
// "Start with Windows" — HKCU\Software\Microsoft\Windows\CurrentVersion\Run
// ---------------------------------------------------------------------------

const RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE: &str = "ClamShellMode";

/// True when the process owns a console window (e.g. started from a shell).
pub fn has_console() -> bool {
    unsafe { !windows::Win32::System::Console::GetConsoleWindow().0.is_null() }
}

/// Print and, for a double-clicked launch, show a message box.
pub fn report(text: &str, error: bool) {
    println!("{text}");
    if std::env::var_os("CLAMSHELL_QUIET").is_some() || has_console() {
        return;
    }
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(text),
            w!("ClamShell Mode"),
            if error {
                windows::Win32::UI::WindowsAndMessaging::MB_OK
                    | windows::Win32::UI::WindowsAndMessaging::MB_ICONERROR
            } else {
                MB_OK | MB_ICONINFORMATION
            },
        );
    }
}

pub fn autostart_enabled() -> bool {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_READ};
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    match hkcu.open_subkey_with_flags(RUN_KEY, KEY_READ) {
        Ok(key) => key.get_value::<String, _>(RUN_VALUE).is_ok(),
        Err(_) => false,
    }
}

pub fn set_autostart(enabled: bool) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let key = hkcu
        .open_subkey_with_flags(RUN_KEY, KEY_WRITE)
        .map_err(|e| format!("Could not open the Run registry key: {e}"))?;
    if enabled {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let value = format!("\"{}\" --tray", exe.display());
        key.set_value(RUN_VALUE, &value)
            .map_err(|e| format!("Could not write the startup entry: {e}"))
    } else {
        remove_autostart_at(&key)
    }
}

/// Point the autostart entry at a specific executable (used by the installer).
pub fn set_autostart_for(exe: &std::path::Path) -> Result<(), String> {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;
    let key = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(RUN_KEY, KEY_WRITE)
        .map_err(|e| format!("Could not open the Run registry key: {e}"))?;
    let value = format!("\"{}\" --tray", exe.display());
    key.set_value(RUN_VALUE, &value)
        .map_err(|e| format!("Could not write the startup entry: {e}"))
}

pub fn remove_autostart() {
    use winreg::enums::{HKEY_CURRENT_USER, KEY_WRITE};
    use winreg::RegKey;
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(RUN_KEY, KEY_WRITE) {
        let _ = remove_autostart_at(&key);
    }
}

fn remove_autostart_at(key: &winreg::RegKey) -> Result<(), String> {
    match key.delete_value(RUN_VALUE) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("Could not remove the startup entry: {e}")),
    }
}

// ---------------------------------------------------------------------------
// Self-test (`--selftest`): read-only diagnostics, no display or power changes.
// ---------------------------------------------------------------------------

pub fn selftest() {
    println!("ClamShell Mode - self test (read only)");
    println!("=====================================");
    println!("executable      : {:?}", std::env::current_exe());
    println!("elevated        : {}", crate::power::is_elevated());

    let monitors = crate::display::enumerate();
    println!("monitors        : {}", monitors.len());
    for m in &monitors {
        println!(
            "  - {:<14} {:<8} {:>5}x{:<5} at ({:>5},{:>5}){} {}",
            m.device,
            m.kind(),
            m.w,
            m.h,
            m.x,
            m.y,
            if m.primary { " [primary]" } else { "" },
            m.friendly
        );
    }
    println!(
        "external panels : {}",
        crate::display::external_count(&monitors)
    );

    let lid = crate::power::read_lid_policy();
    println!(
        "lid close AC    : {} ({:?})",
        crate::power::label(lid.ac),
        lid.ac
    );
    println!(
        "lid close DC    : {} ({:?})",
        crate::power::label(lid.dc),
        lid.dc
    );

    let settings = crate::config::Settings::load();
    println!("settings file   : {:?}", crate::config::settings_path());
    println!("preset          : {:?}", settings.preset);
    println!("hotkey          : {}", settings.hotkey.display());
    println!(
        "autostart entry : {}",
        if autostart_enabled() { "present" } else { "absent" }
    );
    println!("main window     : {:?}", find_main_hwnd().is_some());
    println!("installed       : {}", crate::install::is_installed());
    println!("install dir     : {:?}", crate::install::install_dir());
    println!(
        "start menu lnk  : {:?} ({})",
        crate::install::start_menu_shortcut(),
        crate::install::start_menu_shortcut().exists()
    );
    println!("self test       : ok");
}
