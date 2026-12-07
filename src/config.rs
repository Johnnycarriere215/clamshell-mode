//! Persistent settings for ClamShell Mode.
//!
//! Stored as JSON in `%APPDATA%\ClamShellMode\settings.json`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use global_hotkey::hotkey::Code;

/// The action portfolio the quick-action popup performs.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Preset {
    /// Lid action -> "Do nothing" + display topology -> "Second screen only".
    TrueClamshell,
    /// Lid action -> "Do nothing" + duplicate + a black curtain over the lid panel.
    DuplicateCurtain,
    /// Only changes the lid-close power policy.
    LidOnly,
}

impl Preset {
    pub const ALL: [Preset; 3] = [
        Preset::TrueClamshell,
        Preset::DuplicateCurtain,
        Preset::LidOnly,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Preset::TrueClamshell => "True Clamshell",
            Preset::DuplicateCurtain => "Duplicate + Blackout",
            Preset::LidOnly => "Lid-Close Only",
        }
    }

    pub fn blurb(self) -> &'static str {
        match self {
            Preset::TrueClamshell => {
                "Lid close does nothing and the built-in panel switches off completely. External monitors keep working."
            }
            Preset::DuplicateCurtain => {
                "Lid close does nothing and both panels are mirrored, with a pure-black curtain hiding the built-in panel."
            }
            Preset::LidOnly => {
                "Only the lid-close power policy changes. Display topology is left exactly as it is."
            }
        }
    }

    pub fn badge(self) -> Option<&'static str> {
        match self {
            Preset::TrueClamshell => Some("RECOMMENDED"),
            _ => None,
        }
    }

    pub fn changes_topology(self) -> bool {
        !matches!(self, Preset::LidOnly)
    }

    pub fn summary(self) -> &'static str {
        match self {
            Preset::TrueClamshell => "Built-in panel off · External displays active",
            Preset::DuplicateCurtain => "Panels mirrored · Curtain over built-in panel",
            Preset::LidOnly => "Power policy only · Displays untouched",
        }
    }
}

/// A display topology understood by `DisplaySwitch.exe`.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Topology {
    Internal,
    Duplicate,
    Extend,
    External,
}

impl Topology {
    pub fn switch_arg(self) -> &'static str {
        match self {
            Topology::Internal => "/internal",
            Topology::Duplicate => "/clone",
            Topology::Extend => "/extend",
            Topology::External => "/external",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Topology::Internal => "Show on built-in panel only",
            Topology::Duplicate => "Duplicate (mirror)",
            Topology::Extend => "Extend (default)",
            Topology::External => "Second screen only",
        }
    }
}

/// A recorded global hotkey.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HotkeySpec {
    #[serde(default)]
    pub ctrl: bool,
    #[serde(default)]
    pub alt: bool,
    #[serde(default)]
    pub shift: bool,
    #[serde(default)]
    pub win: bool,
    pub key: String,
}

impl Default for HotkeySpec {
    fn default() -> Self {
        HotkeySpec {
            ctrl: true,
            alt: true,
            shift: false,
            win: false,
            key: "M".to_string(),
        }
    }
}

impl HotkeySpec {
    pub fn has_modifier(&self) -> bool {
        self.ctrl || self.alt || self.shift || self.win
    }

    /// Human readable form, e.g. `Ctrl + Alt + M`.
    pub fn display(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl".to_string());
        }
        if self.alt {
            parts.push("Alt".to_string());
        }
        if self.shift {
            parts.push("Shift".to_string());
        }
        if self.win {
            parts.push("Win".to_string());
        }
        parts.push(pretty_key(&self.key));
        parts.join(" + ")
    }

    pub fn to_code(&self) -> Option<Code> {
        key_to_code(&self.key)
    }

    pub fn to_modifiers(&self) -> Option<global_hotkey::hotkey::Modifiers> {
        use global_hotkey::hotkey::Modifiers;
        let mut m = Modifiers::empty();
        if self.ctrl {
            m |= Modifiers::CONTROL;
        }
        if self.alt {
            m |= Modifiers::ALT;
        }
        if self.shift {
            m |= Modifiers::SHIFT;
        }
        if self.win {
            m |= Modifiers::META;
        }
        if m.is_empty() {
            None
        } else {
            Some(m)
        }
    }
}

fn pretty_key(key: &str) -> String {
    match key {
        "Num0" => "0".into(),
        "Num1" => "1".into(),
        "Num2" => "2".into(),
        "Num3" => "3".into(),
        "Num4" => "4".into(),
        "Num5" => "5".into(),
        "Num6" => "6".into(),
        "Num7" => "7".into(),
        "Num8" => "8".into(),
        "Num9" => "9".into(),
        "ArrowUp" => "Up".into(),
        "ArrowDown" => "Down".into(),
        "ArrowLeft" => "Left".into(),
        "ArrowRight" => "Right".into(),
        other => other.to_string(),
    }
}

fn key_to_code(key: &str) -> Option<Code> {
    let code = match key {
        "A" => Code::KeyA,
        "B" => Code::KeyB,
        "C" => Code::KeyC,
        "D" => Code::KeyD,
        "E" => Code::KeyE,
        "F" => Code::KeyF,
        "G" => Code::KeyG,
        "H" => Code::KeyH,
        "I" => Code::KeyI,
        "J" => Code::KeyJ,
        "K" => Code::KeyK,
        "L" => Code::KeyL,
        "M" => Code::KeyM,
        "N" => Code::KeyN,
        "O" => Code::KeyO,
        "P" => Code::KeyP,
        "Q" => Code::KeyQ,
        "R" => Code::KeyR,
        "S" => Code::KeyS,
        "T" => Code::KeyT,
        "U" => Code::KeyU,
        "V" => Code::KeyV,
        "W" => Code::KeyW,
        "X" => Code::KeyX,
        "Y" => Code::KeyY,
        "Z" => Code::KeyZ,
        "Num0" => Code::Digit0,
        "Num1" => Code::Digit1,
        "Num2" => Code::Digit2,
        "Num3" => Code::Digit3,
        "Num4" => Code::Digit4,
        "Num5" => Code::Digit5,
        "Num6" => Code::Digit6,
        "Num7" => Code::Digit7,
        "Num8" => Code::Digit8,
        "Num9" => Code::Digit9,
        "F1" => Code::F1,
        "F2" => Code::F2,
        "F3" => Code::F3,
        "F4" => Code::F4,
        "F5" => Code::F5,
        "F6" => Code::F6,
        "F7" => Code::F7,
        "F8" => Code::F8,
        "F9" => Code::F9,
        "F10" => Code::F10,
        "F11" => Code::F11,
        "F12" => Code::F12,
        "F13" => Code::F13,
        "F14" => Code::F14,
        "F15" => Code::F15,
        "F16" => Code::F16,
        "F17" => Code::F17,
        "F18" => Code::F18,
        "F19" => Code::F19,
        "F20" => Code::F20,
        "F21" => Code::F21,
        "F22" => Code::F22,
        "F23" => Code::F23,
        "F24" => Code::F24,
        "Space" => Code::Space,
        "Enter" => Code::Enter,
        "Tab" => Code::Tab,
        "Escape" => Code::Escape,
        "Backspace" => Code::Backspace,
        "Insert" => Code::Insert,
        "Delete" => Code::Delete,
        "Home" => Code::Home,
        "End" => Code::End,
        "PageUp" => Code::PageUp,
        "PageDown" => Code::PageDown,
        "ArrowUp" => Code::ArrowUp,
        "ArrowDown" => Code::ArrowDown,
        "ArrowLeft" => Code::ArrowLeft,
        "ArrowRight" => Code::ArrowRight,
        "Minus" => Code::Minus,
        "Equals" => Code::Equal,
        "Comma" => Code::Comma,
        "Period" => Code::Period,
        "Slash" => Code::Slash,
        "Backslash" => Code::Backslash,
        "Semicolon" => Code::Semicolon,
        "Quote" => Code::Quote,
        "Backquote" => Code::Backquote,
        "BracketLeft" => Code::BracketLeft,
        "BracketRight" => Code::BracketRight,
        _ => return None,
    };
    Some(code)
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default)]
pub struct Settings {
    pub preset: Preset,
    pub hotkey: HotkeySpec,
    /// Restore the lid policy when the external monitor disappears or mode is turned off.
    pub auto_revert: bool,
    /// Display topology used when clamshell mode is deactivated.
    pub restore_topology: Topology,
    /// `HKCU\...\Run` entry.
    pub start_with_windows: bool,
    /// Launch straight into the tray.
    pub start_minimized: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            preset: Preset::TrueClamshell,
            hotkey: HotkeySpec::default(),
            auto_revert: true,
            restore_topology: Topology::Extend,
            start_with_windows: false,
            start_minimized: false,
        }
    }
}

pub fn settings_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    base.join("ClamShellMode").join("settings.json")
}

impl Settings {
    pub fn load() -> Settings {
        let path = settings_path();
        match std::fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).unwrap_or_default(),
            Err(_) => Settings::default(),
        }
    }

    pub fn save(&self) {
        let path = settings_path();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, text);
        }
    }
}
