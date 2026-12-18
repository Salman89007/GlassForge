# GlassForge

**Windows 11 to macOS Tahoe Liquid Glass** — written in pure Rust.

GlassForge completely hides the native Windows 11 taskbar across primary and secondary monitors and replaces the Windows desktop chrome with a native, GPU-composited **macOS Tahoe Liquid Glass** environment: a floating Liquid Glass Dock, a full-bleed transparent Top Menu Bar with Control Center, and live DWM Liquid Glass window styling.

## Architecture

GlassForge compiles to **`GlassForge.exe`** and three native x64 Rust hook DLLs loaded sequentially and verified via SHA-256:

| Binary | Role |
| --- | --- |
| `GlassForge.exe` | Studio workbench UI (WebView2 + `tao`/`wry`), live desktop preview, real-time IPC bridge, config persistence, single-instance guard, and emergency restore hotkey (`Ctrl+Alt+Shift+R`). |
| `dwm_glass.dll` | System-wide DWM Liquid Glass compositor (`DWMWA_SYSTEMBACKDROP_TYPE`, `DWMWA_WINDOW_CORNER_PREFERENCE`, specular `DWMWA_BORDER_COLOR`, dark/light mode) with live `SetWinEventHook` and full attribute restoration. |
| `tahoe_dock.dll` | Complete Windows 11 taskbar hider (`Shell_TrayWnd` + `Shell_SecondaryTrayWnd` + Explorer watchdog + work-area adjustment) and Direct2D/DWM Acrylic floating Tahoe Dock with real running app `HICON` extraction, hover magnification, and Clear Glass vs Tinted icon styles. |
| `menubar_hook.dll` | Full-bleed transparent macOS Tahoe top menu bar with live active foreground application tracking, real clock/Wi-Fi/battery indicators, interactive Tahoe menus, and a floating Liquid Glass Control Center popover. |

## Features

- **Complete Windows 11 Taskbar Replacement**: Hides primary and multi-monitor Windows taskbars cleanly with an active watchdog so Explorer never flickers the taskbar back on top, while preserving 100% clean restoration.
- **3 Tahoe Liquid Glass Presets**:
  - **Clear Glass** — All-clear translucent layers with bright specular edges.
  - **Tinted Mist** — Wallpaper-sampled emerald tint for higher text legibility.
  - **Midnight Glass** — Deep smoked glass with crisp rim highlights for night work.
- **4 Independent Desktop Modules**:
  - **Liquid Glass Windows** — Real DWM backdrop, rounded corners, and specular rim highlights.
  - **Transparent Menu Bar** — Full-bleed Tahoe top bar & live Control Center popover.
  - **Tahoe Floating Dock** — Replaces the Windows 11 taskbar with a centered floating glass dock.
  - **Clear Glass App Icons** — Uniform frosted rounded-square glass icons vs full-color tinted glass tiles.
- **Real-Time Material Controls**:
  - **Glass Blur Sigma** (`4–48 px`)
  - **Window Corner Radius** (`8–24 px`)
  - **Glass Tint Opacity** (`20–85 %`)
- **Bulletproof Safety & Recovery**:
  - Click **Restore Win11 Shell** in GlassForge Studio, the Top Menu Bar, Control Center, or Dock context menu at any time.
  - Press **`Ctrl + Alt + Shift + R`** anywhere to immediately restore the Windows 11 taskbar and work area.
  - Panic hook and clean shutdown guards ensure the taskbar is automatically restored on exit.
  - CLI recovery switch: `GlassForge.exe --restore`.

## Quick Start

1. Download the latest `GlassForge-v1.0.0-win64.zip` from [GitHub Releases](https://github.com/Salman89007/GlassForge/releases).
2. Extract all files (`GlassForge.exe`, `dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`) into the same folder.
3. Run **`GlassForge.exe`** and click **Apply Tahoe Glass**.

### CLI Flags

- `GlassForge.exe` — Opens GlassForge Studio.
- `GlassForge.exe --apply` — Opens GlassForge Studio and immediately applies Tahoe Liquid Glass.
- `GlassForge.exe --restore` — Immediately restores the native Windows 11 taskbar and exits.
- `GlassForge.exe --verify-only` — Verifies SHA-256 and ABI exports for all 3 hook DLLs and exits (`0` on success).

## Building from Source

Requires Rust (MSVC toolchain `x86_64-pc-windows-msvc`) on Windows 11:

```powershell
cargo build --workspace --release
```

Outputs are produced in `target\release\`:
- `GlassForge.exe`
- `dwm_glass.dll`
- `tahoe_dock.dll`
- `menubar_hook.dll`

## License

MIT License — Copyright (c) 2026 Salman89007.
