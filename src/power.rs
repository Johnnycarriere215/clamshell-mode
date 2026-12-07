//! Windows power policy integration.
//!
//! Reads and writes the active power scheme's *lid close action* for both the
//! AC (plugged in) and DC (battery) power sources through the Power Management
//! API (`PowrProf.dll` via the `windows` crate).
//!
//! Writing the policy requires administrator rights; the UI surfaces that and
//! offers to relaunch elevated.

use windows::core::GUID;
use windows::Win32::Foundation::{LocalFree, HLOCAL};
use windows::Win32::System::Power::{
    PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex, PowerSetActiveScheme,
    PowerWriteACValueIndex, PowerWriteDCValueIndex,
};

/// Sub-group: "Power buttons and lid".
const SUB_LID_SWITCH: GUID = GUID::from_u128(0x4f971e89_eebd_4455_a8de_9e59040e7347);
/// Setting: "Lid close action".
const SET_LID_ACTION: GUID = GUID::from_u128(0x5ca83367_6e45_459f_a27b_476b1d01c936);

pub const LID_DO_NOTHING: u32 = 0;
pub const LID_SLEEP: u32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LidPolicy {
    pub ac: Option<u32>,
    pub dc: Option<u32>,
}

impl LidPolicy {
    #[allow(dead_code)]
    pub fn is_stealth(&self) -> bool {
        self.ac == Some(LID_DO_NOTHING) && self.dc == Some(LID_DO_NOTHING)
    }
}

#[derive(Debug)]
pub enum WriteError {
    /// The process needs administrator rights to change power settings.
    Denied(String),
    Failed(String),
}

impl WriteError {
    pub fn message(&self) -> String {
        match self {
            WriteError::Denied(m) => m.clone(),
            WriteError::Failed(m) => m.clone(),
        }
    }

    #[allow(dead_code)]
    pub fn is_denied(&self) -> bool {
        matches!(self, WriteError::Denied(_))
    }
}

pub fn label(value: Option<u32>) -> &'static str {
    match value {
        Some(LID_DO_NOTHING) => "Do nothing",
        Some(LID_SLEEP) => "Sleep",
        Some(2) => "Hibernate",
        Some(3) => "Shut down",
        Some(_) => "Custom",
        None => "Unavailable",
    }
}

fn active_scheme() -> Result<GUID, String> {
    let mut raw: *mut GUID = std::ptr::null_mut();
    let status = unsafe { PowerGetActiveScheme(None, &mut raw) };
    if status.0 != 0 || raw.is_null() {
        return Err(format!("PowerGetActiveScheme failed (error {})", status.0));
    }
    let scheme = unsafe { *raw };
    unsafe {
        LocalFree(Some(HLOCAL(raw as *mut core::ffi::c_void)));
    }
    Ok(scheme)
}

pub fn read_lid_policy() -> LidPolicy {
    let scheme = match active_scheme() {
        Ok(s) => s,
        Err(_) => return LidPolicy::default(),
    };
    let mut ac = 0u32;
    let mut dc = 0u32;
    let sub = &SUB_LID_SWITCH as *const GUID;
    let set = &SET_LID_ACTION as *const GUID;
    let ac_ok = unsafe {
        PowerReadACValueIndex(None, Some(&scheme), Some(sub), Some(set), &mut ac).0 == 0
    };
    let dc_ok = unsafe {
        PowerReadDCValueIndex(None, Some(&scheme), Some(sub), Some(set), &mut dc) == 0
    };
    LidPolicy {
        ac: ac_ok.then_some(ac),
        dc: dc_ok.then_some(dc),
    }
}

/// Write the lid close action for both power sources and re-apply the scheme.
pub fn write_lid_policy(policy: LidPolicy) -> Result<(), WriteError> {
    let scheme = active_scheme().map_err(WriteError::Failed)?;
    let ac = policy.ac.unwrap_or(LID_DO_NOTHING);
    let dc = policy.dc.unwrap_or(LID_DO_NOTHING);

    let sub = &SUB_LID_SWITCH as *const GUID;
    let set = &SET_LID_ACTION as *const GUID;

    let ac_status = unsafe {
        PowerWriteACValueIndex(None, &scheme, Some(sub), Some(set), ac).0
    };
    let dc_status = unsafe {
        PowerWriteDCValueIndex(None, &scheme, Some(sub), Some(set), dc)
    };
    let apply_status = unsafe { PowerSetActiveScheme(None, Some(&scheme)).0 };

    for (name, status) in [
        ("AC", ac_status),
        ("DC", dc_status),
        ("apply", apply_status),
    ] {
        if status != 0 {
            let detail = format!(
                "Windows refused the {} lid policy write (error {}). \
                 Lid-close policy is a machine-wide setting and needs administrator rights.",
                name, status
            );
            return Err(if status == 5 {
                WriteError::Denied(detail)
            } else {
                WriteError::Failed(detail)
            });
        }
    }
    Ok(())
}

/// True when this process is running elevated.
pub fn is_elevated() -> bool {
    unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
}

/// Relaunch this executable with a UAC prompt.
pub fn restart_elevated() -> Result<(), String> {
    use windows::core::HSTRING;
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let exe_w = HSTRING::from(exe.as_os_str().to_string_lossy().to_string());
    let verb = HSTRING::from("runas");
    let args = HSTRING::from("--elevated");
    let result = unsafe {
        ShellExecuteW(None, &verb, &exe_w, &args, None, SW_SHOWNORMAL)
    };
    // ShellExecuteW returns a value > 32 on success.
    if result.0 as isize > 32 {
        Ok(())
    } else {
        Err("Elevation was cancelled or failed.".to_string())
    }
}
