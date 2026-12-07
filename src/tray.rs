//! Windows system tray icon + context menu.

use tray_icon::menu::{
    CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem,
};
use tray_icon::{TrayIcon, TrayIconBuilder};

use crate::icon;

pub const ID_OPEN: &str = "clamshell.open";
pub const ID_TOGGLE: &str = "clamshell.toggle";
pub const ID_PRESET_TRUE: &str = "clamshell.preset.true";
pub const ID_PRESET_DUP: &str = "clamshell.preset.duplicate";
pub const ID_PRESET_LID: &str = "clamshell.preset.lid";
pub const ID_QUIT: &str = "clamshell.quit";

pub struct Tray {
    pub icon: TrayIcon,
    pub toggle: MenuItem,
    pub preset_true: CheckMenuItem,
    pub preset_dup: CheckMenuItem,
    pub preset_lid: CheckMenuItem,
}

/// Resolve a menu event to one of the stable ids above.
pub fn resolve(event: &MenuEvent) -> String {
    event.id.0.clone()
}

pub fn build() -> Result<Tray, String> {
    let menu = Menu::new();

    let open = MenuItem::with_id(
        MenuId::new(ID_OPEN),
        "Open ClamShell Mode",
        true,
        None,
    );
    let toggle = MenuItem::with_id(
        MenuId::new(ID_TOGGLE),
        "Activate Clamshell Mode",
        true,
        None,
    );
    let preset_true = CheckMenuItem::with_id(
        MenuId::new(ID_PRESET_TRUE),
        "Preset: True Clamshell",
        true,
        true,
        None,
    );
    let preset_dup = CheckMenuItem::with_id(
        MenuId::new(ID_PRESET_DUP),
        "Preset: Duplicate + Blackout",
        true,
        false,
        None,
    );
    let preset_lid = CheckMenuItem::with_id(
        MenuId::new(ID_PRESET_LID),
        "Preset: Lid-Close Only",
        true,
        false,
        None,
    );
    let quit = MenuItem::with_id(MenuId::new(ID_QUIT), "Quit", true, None);

    let sep_open = PredefinedMenuItem::separator();
    let sep_presets = PredefinedMenuItem::separator();
    let sep_quit = PredefinedMenuItem::separator();

    let _ = menu.append_items(&[
        &open,
        &sep_open,
        &toggle,
        &sep_presets,
        &preset_true,
        &preset_dup,
        &preset_lid,
        &sep_quit,
        &quit,
    ]);

    let icon = icon::tray_icon(32).ok_or_else(|| "Could not build the tray icon.".to_string())?;

    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("ClamShell Mode — standby")
        .with_icon(icon)
        .build()
        .map_err(|e| format!("Could not create the tray icon: {e}"))?;

    Ok(Tray {
        icon: tray,
        toggle,
        preset_true,
        preset_dup,
        preset_lid,
    })
}
