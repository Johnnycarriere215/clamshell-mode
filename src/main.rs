//! ClamShell Mode — a Clamshell & Stealth Display Controller for Windows.
//!
//! Release builds are GUI subsystems, so no console window is created.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod display;
mod icon;
mod install;
mod popup;
mod power;
mod tray;
mod ui;
mod win;

use std::sync::Arc;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    // Read-only diagnostics, used for verification: no display or power writes.
    if args.iter().any(|a| a == "--selftest") {
        win::selftest();
        return Ok(());
    }

    // Installer entry points (per-user, no admin rights needed).
    if args.iter().any(|a| a == "--install") {
        match install::install() {
            Ok(report) => win::report(
                &format!(
                    "ClamShell Mode installed.\n\nApp: {}\nStart menu: {}{}",
                    report.exe.display(),
                    report.shortcut.display(),
                    if report.copied { "" } else { "\n\n(already up to date)" }
                ),
                false,
            ),
            Err(e) => win::report(&format!("Install failed.\n\n{e}"), true),
        }
        return Ok(());
    }
    if args.iter().any(|a| a == "--uninstall") {
        match install::uninstall() {
            Ok(()) => win::report("ClamShell Mode has been uninstalled.", false),
            Err(e) => win::report(&format!("Uninstall failed.\n\n{e}"), true),
        }
        return Ok(());
    }

    if !win::acquire_single_instance() {
        win::message_box(
            "ClamShell Mode is already running.\nLook for the icon in the notification area.",
            "ClamShell Mode",
        );
        return Ok(());
    }

    let mut settings = config::Settings::load();
    // The registry is the source of truth for the autostart entry.
    settings.start_with_windows = win::autostart_enabled();
    if args.iter().any(|a| a == "--tray") {
        settings.start_minimized = true;
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("ClamShell Mode")
            .with_app_id("clamshell-mode")
            .with_inner_size([ui::WINDOW_W as f32, ui::WINDOW_H as f32])
            .with_min_inner_size([ui::WINDOW_MIN_W as f32, ui::WINDOW_MIN_H as f32])
            .with_decorations(false)
            .with_transparent(false)
            .with_resizable(true)
            .with_icon(Arc::new(icon::egui_icon(64))),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "ClamShell Mode",
        options,
        Box::new(move |cc| {
            ui::apply_style(&cc.egui_ctx);
            Ok(Box::new(app::ClamApp::new(cc, settings)))
        }),
    )
}
