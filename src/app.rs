//! Application state, the clamshell engine and the eframe application.

use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::egui;
use global_hotkey::hotkey::HotKey;
use tray_icon::menu::MenuEvent;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

use crate::config::{HotkeySpec, Preset, Settings, Topology};
use crate::display::{self, MonitorInfo};
use crate::popup;
use crate::power::{self, LidPolicy};
use crate::tray;
use crate::ui;
use crate::win;

pub type SharedRef = Arc<Mutex<Shared>>;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum View {
    Settings,
    Popup,
}

/// Sidebar pages of the dashboard.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Modes,
    Displays,
    Settings,
}

pub struct Status {
    pub lid: LidPolicy,
    pub monitors: Vec<MonitorInfo>,
    pub clamshell: bool,
    pub curtain: bool,
    pub elevated: bool,
}

impl Status {
    fn new() -> Status {
        Status {
            lid: LidPolicy::default(),
            monitors: Vec::new(),
            clamshell: false,
            curtain: false,
            elevated: false,
        }
    }
}

pub struct Shared {
    pub settings: Settings,
    pub status: Status,
    pub view: View,
    pub page: Page,
    pub show_window: bool,
    pub recording: bool,
    pub error: Option<String>,
    pub notice: Option<(String, Instant)>,
    pub log: Vec<String>,
    activated_at: Option<Instant>,
}

impl Shared {
    pub fn new(settings: Settings) -> Shared {
        Shared {
            settings,
            status: Status::new(),
            view: View::Settings,
            page: Page::Home,
            show_window: true,
            recording: false,
            error: None,
            notice: None,
            log: Vec::new(),
            activated_at: None,
        }
    }

    pub fn refresh(&mut self) {
        self.status.lid = power::read_lid_policy();
        self.status.monitors = display::enumerate();
        self.status.curtain = display::curtain_active();
        self.status.elevated = power::is_elevated();
    }

    pub fn log(&mut self, message: impl Into<String>) {
        let stamp = chrono_stamp();
        self.log.push(format!("{stamp}  {}", message.into()));
        if self.log.len() > 40 {
            self.log.remove(0);
        }
    }

    pub fn save(&mut self) {
        self.settings.save();
    }

    pub fn set_preset(&mut self, preset: Preset) {
        if self.settings.preset != preset {
            self.settings.preset = preset;
            self.save();
            self.log(format!("Preset set to {}", preset.title()));
            if self.status.clamshell {
                self.activate();
            }
        }
    }

    /// Enable clamshell mode using the configured preset.
    pub fn activate(&mut self) {
        let preset = self.settings.preset;
        let external = display::external_count(&self.status.monitors);

        if preset.changes_topology() && external == 0 {
            self.error = Some(
                "No external display detected. Connect an external monitor before enabling \
                 clamshell mode."
                    .to_string(),
            );
            self.refresh();
            return;
        }

        self.error = None;

        // 1. Lid-close power policy -> "Do nothing".
        let policy = LidPolicy {
            ac: Some(power::LID_DO_NOTHING),
            dc: Some(power::LID_DO_NOTHING),
        };
        match power::write_lid_policy(policy) {
            Ok(()) => self.log("Lid-close action set to \"Do nothing\" (AC + DC)"),
            Err(err) => {
                self.error = Some(err.message());
                self.log("Lid-close policy could not be written");
            }
        }

        // 2. Display topology.
        match preset {
            Preset::TrueClamshell => match display::apply_topology(Topology::External) {
                Ok(()) => self.log("Display topology -> Second screen only"),
                Err(e) => self.error = Some(e),
            },
            Preset::DuplicateCurtain => match display::apply_topology(Topology::Duplicate) {
                Ok(()) => self.log("Display topology -> Duplicate"),
                Err(e) => self.error = Some(e),
            },
            Preset::LidOnly => self.log("Display topology left untouched"),
        }

        // 3. Blackout curtain over the built-in panel.
        if preset == Preset::DuplicateCurtain {
            if let Some(monitor) = display::internal_monitor() {
                match display::show_curtain(monitor.rect()) {
                    Ok(()) => self.log(format!(
                        "Blackout curtain over {} ({})",
                        monitor.device,
                        monitor.label()
                    )),
                    Err(e) => self.error = Some(e),
                }
            } else {
                self.error = Some("No built-in monitor found for the blackout curtain.".into());
            }
        } else {
            display::hide_curtain();
        }

        self.status.clamshell = true;
        self.activated_at = Some(Instant::now());
        self.notice = Some((format!("{} active", preset.title()), Instant::now()));
        self.refresh();
    }

    /// Restore the lid-close policy and the display topology.
    pub fn deactivate(&mut self) {
        display::hide_curtain();
        let preset = self.settings.preset;
        if preset.changes_topology() {
            let restore = self.settings.restore_topology;
            match display::apply_topology(restore) {
                Ok(()) => self.log(format!("Display topology restored -> {}", restore.label())),
                Err(e) => self.error = Some(e),
            }
        }
        let restore = LidPolicy {
            ac: Some(power::LID_SLEEP),
            dc: Some(power::LID_SLEEP),
        };
        match power::write_lid_policy(restore) {
            Ok(()) => self.log("Lid-close action restored to \"Sleep\" (AC + DC)"),
            Err(err) => {
                self.error = Some(err.message());
                self.log("Lid-close policy could not be restored");
            }
        }
        self.status.clamshell = false;
        self.activated_at = None;
        self.notice = Some(("Clamshell mode off".to_string(), Instant::now()));
        self.refresh();
    }

    pub fn toggle(&mut self) {
        if self.status.clamshell {
            self.deactivate();
        } else {
            self.activate();
        }
    }

    /// Apply a display topology straight away (Displays page).
    pub fn switch_topology(&mut self, topology: Topology) {
        match display::apply_topology(topology) {
            Ok(()) => {
                self.log(format!("Display topology -> {}", topology.label()));
                self.notice = Some((format!("{} applied", topology.label()), Instant::now()));
            }
            Err(e) => self.error = Some(e),
        }
        self.refresh();
    }

    /// Show or hide the software blackout curtain (Displays page).
    pub fn toggle_curtain(&mut self) {
        if display::curtain_active() {
            display::hide_curtain();
            self.log("Blackout curtain hidden");
        } else if let Some(monitor) = display::internal_monitor() {
            match display::show_curtain(monitor.rect()) {
                Ok(()) => self.log(format!(
                    "Blackout curtain over {} ({})",
                    monitor.device,
                    monitor.label()
                )),
                Err(e) => self.error = Some(e),
            }
        } else {
            self.error = Some("No built-in monitor found for the blackout curtain.".to_string());
        }
        self.refresh();
    }

    /// Safety net: restore everything when the external display disappears.
    fn maybe_auto_revert(&mut self) {
        if !self.settings.auto_revert || !self.status.clamshell {
            return;
        }
        if !self.settings.preset.changes_topology() {
            return;
        }
        if let Some(at) = self.activated_at {
            if at.elapsed() < Duration::from_secs(6) {
                return;
            }
        }
        if display::external_count(&self.status.monitors) == 0 {
            self.deactivate();
            self.notice = Some((
                "Auto-reverted: external display disconnected".to_string(),
                Instant::now(),
            ));
            self.log("Auto-revert triggered (no external display)");
        }
    }
}

fn chrono_stamp() -> String {
    // Local-time-free clock stamp: seconds since midnight would be less useful
    // than the wall clock, so use the system time formatted as HH:MM:SS.
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let secs = now % 86_400;
    format!("{:02}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60)
}

pub fn shared_ref(settings: Settings) -> SharedRef {
    Arc::new(Mutex::new(Shared::new(settings)))
}

/// Background worker: pumps the global hotkey + tray menu channels and keeps
/// status in sync, so everything keeps working while the window is in the tray.
pub fn spawn_worker(shared: SharedRef, ctx: egui::Context) {
    std::thread::spawn(move || {
        let mut last_tick = Instant::now();
        loop {
            // Global hotkey -------------------------------------------------
            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.state == HotKeyState::Pressed {
                    {
                        let mut state = shared.lock().unwrap();
                        state.view = View::Popup;
                        state.show_window = true;
                        state.error = None;
                    }
                    win::show_popup(popup::WIDTH, popup::HEIGHT);
                    ctx.request_repaint();
                }
            }

            // Tray menu -----------------------------------------------------
            while let Ok(event) = MenuEvent::receiver().try_recv() {
                let id = tray::resolve(&event);
                match id.as_str() {
                    tray::ID_OPEN => {
                        {
                            let mut state = shared.lock().unwrap();
                            state.view = View::Settings;
                            state.show_window = true;
                        }
                        ctx.request_repaint();
                        win::show_dashboard(ui::WINDOW_W, ui::WINDOW_H);
                    }
                    tray::ID_TOGGLE => {
                        shared.lock().unwrap().toggle();
                        ctx.request_repaint();
                    }
                    tray::ID_PRESET_TRUE => {
                        let mut state = shared.lock().unwrap();
                        state.set_preset(Preset::TrueClamshell);
                        drop(state);
                        ctx.request_repaint();
                    }
                    tray::ID_PRESET_DUP => {
                        let mut state = shared.lock().unwrap();
                        state.set_preset(Preset::DuplicateCurtain);
                        drop(state);
                        ctx.request_repaint();
                    }
                    tray::ID_PRESET_LID => {
                        let mut state = shared.lock().unwrap();
                        state.set_preset(Preset::LidOnly);
                        drop(state);
                        ctx.request_repaint();
                    }
                    tray::ID_QUIT => {
                        let mut state = shared.lock().unwrap();
                        if state.status.clamshell {
                            state.deactivate();
                        }
                        display::hide_curtain();
                        state.save();
                        drop(state);
                        std::process::exit(0);
                    }
                    _ => {}
                }
            }

            // Periodic housekeeping ----------------------------------------
            if last_tick.elapsed() >= Duration::from_millis(1500) {
                last_tick = Instant::now();
                {
                    let mut state = shared.lock().unwrap();
                    state.refresh();
                    state.maybe_auto_revert();
                }
                ctx.request_repaint();
            }

            std::thread::sleep(Duration::from_millis(40));
        }
    });
}

// ---------------------------------------------------------------------------
// eframe application
// ---------------------------------------------------------------------------

pub struct ClamApp {
    shared: SharedRef,
    hotkey_manager: Option<GlobalHotKeyManager>,
    registered: Option<(HotkeySpec, HotKey)>,
    hotkey_error: Option<String>,
    tray: Option<tray::Tray>,
    tray_active: Option<bool>,
    tray_preset: Option<Preset>,
    hwnd: Option<isize>,
    chrome_pending: u8,
    applied_view: Option<View>,
    shown: bool,
    first_frame: bool,
}

impl ClamApp {
    pub fn new(cc: &eframe::CreationContext<'_>, settings: Settings) -> ClamApp {
        let start_minimized = settings.start_minimized;
        let shared = shared_ref(settings);
        shared.lock().unwrap().refresh();

        let tray = match tray::build() {
            Ok(tray) => Some(tray),
            Err(e) => {
                shared.lock().unwrap().error = Some(e);
                None
            }
        };

        let hotkey_manager = GlobalHotKeyManager::new().ok();

        let mut app = ClamApp {
            shared: shared.clone(),
            hotkey_manager,
            registered: None,
            hotkey_error: None,
            tray,
            tray_active: None,
            tray_preset: None,
            hwnd: None,
            chrome_pending: 8,
            applied_view: None,
            shown: !start_minimized,
            first_frame: true,
        };

        app.sync_hotkey();
        if start_minimized {
            app.shared.lock().unwrap().show_window = false;
        } else {
            app.shared.lock().unwrap().view = View::Settings;
        }

        spawn_worker(shared, cc.egui_ctx.clone());
        app
    }

    fn sync_hotkey(&mut self) {
        let spec = self.shared.lock().unwrap().settings.hotkey.clone();
        if let Some((current, _)) = &self.registered {
            if *current == spec {
                return;
            }
        }
        let Some(manager) = &self.hotkey_manager else {
            self.hotkey_error = Some("The global hotkey manager could not start.".into());
            return;
        };
        if let Some((_, old)) = self.registered.take() {
            let _ = manager.unregister(old);
        }
        let (Some(modifiers), Some(code)) = (spec.to_modifiers(), spec.to_code()) else {
            self.hotkey_error = Some("That hotkey is not supported.".into());
            return;
        };
        let hotkey = HotKey::new(Some(modifiers), code);
        match manager.register(hotkey) {
            Ok(()) => {
                self.hotkey_error = None;
                self.registered = Some((spec, hotkey));
            }
            Err(e) => {
                self.hotkey_error = Some(format!(
                    "{} is already used by another application ({e}).",
                    spec.display()
                ));
            }
        }
    }

    fn sync_tray(&mut self) {
        let (clamshell, preset) = {
            let state = self.shared.lock().unwrap();
            (state.status.clamshell, state.settings.preset)
        };
        if let Some(tray) = &self.tray {
            if self.tray_active != Some(clamshell) {
                self.tray_active = Some(clamshell);
                let tip = if clamshell {
                    "ClamShell Mode — active"
                } else {
                    "ClamShell Mode — standby"
                };
                let _ = tray.icon.set_tooltip(Some(tip));
                let _ = tray.toggle.set_text(if clamshell {
                    "Deactivate Clamshell Mode"
                } else {
                    "Activate Clamshell Mode"
                });
            }
            if self.tray_preset != Some(preset) {
                self.tray_preset = Some(preset);
                let _ = tray.preset_true.set_checked(preset == Preset::TrueClamshell);
                let _ = tray.preset_dup.set_checked(preset == Preset::DuplicateCurtain);
                let _ = tray.preset_lid.set_checked(preset == Preset::LidOnly);
            }
        }
    }
}

impl eframe::App for ClamApp {
    /// Runs before every UI pass — and also while the window is hidden, which is
    /// what lets the dashboard be re-opened from the tray.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.hwnd.is_none() {
            self.hwnd = win::find_main_hwnd().map(|h| h.0 as isize);
        }

        // DWM chrome needs a re-apply after the window's decorations change, so
        // it is repeated for a few frames instead of only once at startup.
        if self.chrome_pending > 0 {
            if let Some(raw) = self.hwnd {
                win::tune_window_chrome(windows::Win32::Foundation::HWND(
                    raw as *mut core::ffi::c_void,
                ));
                self.chrome_pending -= 1;
            }
        }

        self.sync_hotkey();
        self.sync_tray();

        let state = self.shared.lock().unwrap();

        // The dashboard is borderless, so a snap (drag to the top edge) can
        // leave it maximized — a state it has no way back out of. Put it back
        // to its designed size instead.
        if let Some(raw) = self.hwnd {
            let hwnd = windows::Win32::Foundation::HWND(raw as *mut core::ffi::c_void);
            if win::is_zoomed(hwnd) {
                let (w, h) = match state.view {
                    View::Popup => (popup::WIDTH, popup::HEIGHT),
                    View::Settings => (ui::WINDOW_W, ui::WINDOW_H),
                };
                win::restore_window(hwnd, w, h);
            }
        }

        if state.show_window != self.shown {
            self.shown = state.show_window;
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(self.shown));
            if self.shown {
                ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
            }
        }

        if self.applied_view != Some(state.view) {
            self.applied_view = Some(state.view);
            ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            self.chrome_pending = 4;
            match state.view {
                View::Popup => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                        egui::WindowLevel::AlwaysOnTop,
                    ));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        popup::WIDTH as f32,
                        popup::HEIGHT as f32,
                    )));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
                }
                View::Settings => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(
                        egui::WindowLevel::Normal,
                    ));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(
                        ui::WINDOW_W as f32,
                        ui::WINDOW_H as f32,
                    )));
                    ctx.send_viewport_cmd(egui::ViewportCommand::MinInnerSize(egui::vec2(
                        ui::WINDOW_MIN_W as f32,
                        ui::WINDOW_MIN_H as f32,
                    )));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                }
            }
        }

        if self.first_frame {
            self.first_frame = false;
            if !state.show_window {
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let mut state = self.shared.lock().unwrap();

        // The window's close button parks the app in the notification area.
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            state.show_window = false;
            self.shown = false;
        }

        ui.painter().rect_filled(
            ui.max_rect(),
            egui::CornerRadius::same(0),
            ui::theme::BG,
        );

        let mut dismiss = false;
        match state.view {
            View::Popup => {
                if popup::show(ui, &mut state, self.hotkey_error.as_deref()) {
                    dismiss = true;
                }
            }
            View::Settings => ui::dashboard(ui, &mut state, self.hotkey_error.as_deref()),
        }

        if dismiss {
            state.show_window = false;
        }
        if let Some((_, at)) = state.notice {
            if at.elapsed() > Duration::from_secs(7) {
                state.notice = None;
            }
        }

        drop(state);
        ctx.request_repaint_after(Duration::from_millis(150));
    }
}
