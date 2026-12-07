//! Display topology switching and the software blackout curtain.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Once;

use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    CreateSolidBrush, EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    LoadCursorW, PostMessageW, PostQuitMessage, RegisterClassW, SetCursor, SetWindowPos,
    ShowWindow, TranslateMessage, CS_HREDRAW, CS_VREDRAW, HWND_TOPMOST, MSG, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, SW_SHOWNOACTIVATE, WM_CLOSE, WM_DESTROY, WM_SETCURSOR, WNDCLASSW,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::config::Topology;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MonitorInfo {
    pub device: String,
    pub friendly: String,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub primary: bool,
    pub internal: bool,
}

impl MonitorInfo {
    pub fn rect(&self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.w, self.h)
    }

    pub fn label(&self) -> String {
        format!("{}×{}", self.w, self.h)
    }

    pub fn kind(&self) -> &'static str {
        if self.internal {
            "Built-in"
        } else {
            "External"
        }
    }
}

/// Map of GDI device name (e.g. `\\.\DISPLAY1`) to (is_internal, friendly name).
fn display_config_map() -> std::collections::HashMap<String, (bool, String)> {
    use windows::Win32::Devices::Display::{
        DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes, QueryDisplayConfig,
        DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
        DISPLAYCONFIG_MODE_INFO, DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
        DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME,
        DISPLAYCONFIG_TARGET_DEVICE_NAME, QDC_ONLY_ACTIVE_PATHS,
    };

    let mut map = std::collections::HashMap::new();
    unsafe {
        let mut path_count = 0u32;
        let mut mode_count = 0u32;
        if GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut path_count, &mut mode_count).0 != 0
        {
            return map;
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); path_count as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); mode_count as usize];
        if QueryDisplayConfig(
            QDC_ONLY_ACTIVE_PATHS,
            &mut path_count,
            paths.as_mut_ptr(),
            &mut mode_count,
            modes.as_mut_ptr(),
            None,
        )
        .0 != 0
        {
            return map;
        }

        for path in paths.iter().take(path_count as usize) {
            let mut source = DISPLAYCONFIG_SOURCE_DEVICE_NAME::default();
            source.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME;
            source.header.size = std::mem::size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32;
            source.header.adapterId = path.sourceInfo.adapterId;
            source.header.id = path.sourceInfo.id;
            if DisplayConfigGetDeviceInfo(&mut source.header) != 0 {
                continue;
            }
            let device = PCWSTR(source.viewGdiDeviceName.as_ptr())
                .to_string()
                .unwrap_or_default();

            let mut target = DISPLAYCONFIG_TARGET_DEVICE_NAME::default();
            target.header.r#type = DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME;
            target.header.size = std::mem::size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32;
            target.header.adapterId = path.targetInfo.adapterId;
            target.header.id = path.targetInfo.id;
            if DisplayConfigGetDeviceInfo(&mut target.header) != 0 {
                continue;
            }
            let friendly = PCWSTR(target.monitorFriendlyDeviceName.as_ptr())
                .to_string()
                .unwrap_or_default();
            let internal = target.outputTechnology == DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL;
            map.insert(device, (internal, friendly));
        }
    }
    map
}

unsafe extern "system" fn monitor_enum_proc(
    monitor: HMONITOR,
    _hdc: HDC,
    _rect: *mut RECT,
    data: LPARAM,
) -> windows::core::BOOL {
    let list = &mut *(data.0 as *mut Vec<(String, i32, i32, i32, i32, bool)>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = std::mem::size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(monitor, &mut info.monitorInfo).as_bool() {
        let device = PCWSTR(info.szDevice.as_ptr()).to_string().unwrap_or_default();
        let r = info.monitorInfo.rcMonitor;
        let primary = (info.monitorInfo.dwFlags & 1) != 0; // MONITORINFOF_PRIMARY
        list.push((
            device,
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            primary,
        ));
    }
    windows::core::BOOL(1)
}

pub fn enumerate() -> Vec<MonitorInfo> {
    let map = display_config_map();
    let mut raw: Vec<(String, i32, i32, i32, i32, bool)> = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(None, None, Some(monitor_enum_proc), LPARAM(&mut raw as *mut _ as isize));
    }
    let mut monitors: Vec<MonitorInfo> = raw
        .into_iter()
        .map(|(device, x, y, w, h, primary)| {
            let (internal, friendly) = map
                .get(&device)
                .cloned()
                .unwrap_or((false, String::new()));
            MonitorInfo {
                device,
                friendly,
                x,
                y,
                w,
                h,
                primary,
                internal,
            }
        })
        .collect();

    // Fallback only when DisplayConfig told us nothing: a laptop with exactly
    // one active panel and no config data is assumed to be the built-in screen.
    let any_known = monitors.iter().any(|m| map.contains_key(&m.device));
    if !any_known && monitors.len() == 1 {
        monitors[0].internal = true;
    }
    monitors.sort_by_key(|m| (!m.primary, m.x));
    monitors
}

pub fn external_count(monitors: &[MonitorInfo]) -> usize {
    monitors.iter().filter(|m| !m.internal).count()
}

pub fn internal_monitor() -> Option<MonitorInfo> {
    let monitors = enumerate();
    monitors
        .iter()
        .find(|m| m.internal)
        .cloned()
        .or_else(|| monitors.first().cloned())
}

/// Switch the Windows display topology with `DisplaySwitch.exe`.
pub fn apply_topology(topology: Topology) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    let exe = std::env::var("SystemRoot")
        .map(|root| format!("{}\\System32\\DisplaySwitch.exe", root))
        .unwrap_or_else(|_| "C:\\Windows\\System32\\DisplaySwitch.exe".to_string());
    if !std::path::Path::new(&exe).exists() {
        return Err("DisplaySwitch.exe was not found.".to_string());
    }
    std::process::Command::new(exe)
        .arg(topology.switch_arg())
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Could not switch display topology: {e}"))
}

// ---------------------------------------------------------------------------
// Software blackout curtain
// ---------------------------------------------------------------------------

static CURTAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static CLASS_ONCE: Once = Once::new();

const CLASS_NAME: PCWSTR = w!("ClamShellBlackoutCurtain");

unsafe fn register_curtain_class() {
    CLASS_ONCE.call_once(|| {
        let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
            .map(|m| m.into())
            .unwrap_or_default();
        let class = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(curtain_proc),
            hInstance: instance,
            hCursor: LoadCursorW(None, windows::Win32::UI::WindowsAndMessaging::IDC_ARROW)
                .unwrap_or_default(),
            // Pure black background, #000000.
            hbrBackground: CreateSolidBrush(windows::Win32::Foundation::COLORREF(0x0000_0000)),
            lpszClassName: CLASS_NAME,
            ..Default::default()
        };
        RegisterClassW(&class);
    });
}

unsafe extern "system" fn curtain_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_SETCURSOR => {
            // Hide the cursor while it is over the curtain.
            SetCursor(None);
            LRESULT(1)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            CURTAIN_HWND.store(0, Ordering::SeqCst);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

pub fn curtain_active() -> bool {
    CURTAIN_HWND.load(Ordering::SeqCst) != 0
}

/// Cover `rect` (physical pixels) with a borderless, topmost black window.
pub fn show_curtain(rect: (i32, i32, i32, i32)) -> Result<(), String> {
    let (x, y, w, h) = rect;
    if w <= 0 || h <= 0 {
        return Err("The built-in monitor has no valid geometry.".to_string());
    }

    let existing = CURTAIN_HWND.load(Ordering::SeqCst);
    if existing != 0 {
        unsafe {
            let _ = SetWindowPos(
                HWND(existing as *mut core::ffi::c_void),
                Some(HWND_TOPMOST),
                x,
                y,
                w,
                h,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            );
        }
        return Ok(());
    }

    let (tx, rx) = std::sync::mpsc::channel::<Result<(), String>>();
    std::thread::spawn(move || unsafe {
        register_curtain_class();
        let instance = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)
            .map(|m| m.into())
            .unwrap_or_default();
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            CLASS_NAME,
            w!("Blackout"),
            WS_POPUP,
            x,
            y,
            w,
            h,
            None,
            None,
            Some(instance),
            None,
        );
        let hwnd = match hwnd {
            Ok(h) if !h.is_invalid() => h,
            _ => {
                let _ = tx.send(Err("Could not create the blackout window.".to_string()));
                return;
            }
        };
        CURTAIN_HWND.store(hwnd.0 as isize, Ordering::SeqCst);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            x,
            y,
            w,
            h,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = tx.send(Ok(()));

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        CURTAIN_HWND.store(0, Ordering::SeqCst);
    });

    match rx.recv_timeout(std::time::Duration::from_secs(3)) {
        Ok(Ok(())) => Ok(()),
        Ok(Err(e)) => Err(e),
        Err(_) => Err("The blackout curtain did not start in time.".to_string()),
    }
}

pub fn hide_curtain() {
    let hwnd = CURTAIN_HWND.swap(0, Ordering::SeqCst);
    if hwnd != 0 {
        unsafe {
            let _ = PostMessageW(
                Some(HWND(hwnd as *mut core::ffi::c_void)),
                WM_CLOSE,
                WPARAM(0),
                LPARAM(0),
            );
        }
    }
}
