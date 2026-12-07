# ClamShell Mode

A Clamshell & Stealth Display Controller for Windows — keeps the laptop awake with the lid
closed and the built-in panel dark, while external monitors keep working.

Rust + `eframe`/`egui`, single executable, no installer runtime needed.

## Build

```bash
cargo build --release
```

Produces `target\release\clamshell-mode.exe` (~5.7 MB, icon and version info embedded).
The icon/version resources are compiled with `rc.exe` from the Windows SDK; if it is missing
the build still succeeds, just without the shell icon.

## Install (per user, no admin rights)

```bash
target\release\clamshell-mode.exe --install
```

This copies the app to `%LOCALAPPDATA%\Programs\ClamShell Mode`, adds **ClamShell Mode** to the
Start menu / app launcher, and registers an entry in Settings → Apps so it can be removed like
any other program. Run the same command again to update an existing install.

Remove it with `--uninstall` (or Settings → Apps → ClamShell Mode).

## Command line

| Flag | Purpose |
| --- | --- |
| `--install` | Install for the current user (app launcher + uninstall entry) |
| `--uninstall` | Remove shortcuts and registration |
| `--tray` | Start hidden in the notification area (used by the autostart entry) |
| `--selftest` | Read-only diagnostics: monitors, lid policy, install state |

## Files

- Settings: `%APPDATA%\ClamShellMode\settings.json`
- Installed app: `%LOCALAPPDATA%\Programs\ClamShell Mode\`
- Autostart: `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` → `ClamShellMode`

## Notes

- Changing the lid-close power policy needs administrator rights. Display switching, the
  blackout curtain, the popup and the hotkey all work without elevation; the dashboard offers
  **Restart as administrator** when the policy is read-only.
- Default hotkey is **Ctrl + Alt + M** (customisable); Enter activates, Esc dismisses.
