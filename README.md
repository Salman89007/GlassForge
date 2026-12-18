# GlassForge v2.0.1

**Windows 11 to macOS Tahoe Liquid Glass** — written in pure Rust.

GlassForge completely hides the native Windows 11 taskbar across primary and secondary monitors and replaces the Windows desktop chrome with a native, GPU-composited **macOS Tahoe Liquid Glass** environment: a customizable floating Liquid Glass Dock (Bottom / Left / Right, dynamic sizing, wave magnification, real desktop Magic Lamp Genie minimize/restore animations, and auto-hide), a native Top AppBar Menu Bar with bridged System Tray icons and Quick Controls Control Center, and live DWM Liquid Glass window styling.

## What's New in v2.0.1

- **Real Desktop Magic Lamp (Genie) & Scale Minimize/Restore Animations**:
  - Real 60 FPS per-pixel alpha (`UpdateLayeredWindow`) two-phase cubic-bezier **Magic Lamp (Genie)** funnel and **Scale** animations in `tahoe_dock.dll` when minimizing or restoring any Windows 11 app from the Dock or clicking any window's native minimize button (supporting Bottom, Left, and Right Dock positions + automatic Dock peek).
- **Zero Top Menu Bar Overlap & Zero Bottom Empty Strip**:
  - `menubar_hook.dll` registers a native Windows Top AppBar (`SHAppBarMessage` `ABE_TOP`) so Windows natively reserves the exact 30px (DPI-scaled) top Menu Bar zone, and `dwm_glass.dll` automatically fits open, maximized, and newly launched apps cleanly below the Menu Bar.
  - `tahoe_dock.dll` cleanly releases Explorer's 48px bottom taskbar reservation (`ABS_AUTOHIDE` + saved backup restored on exit/`--restore`) and removes any dead bottom strip so every open or maximized app utilizes 100% of the vertical space below the Menu Bar all the way down to the bottom edge.
- **Upgraded 6-App Interactive Desktop Preview & Strict Design Palette**:
  - Strict adherence to the GlassForge Design System palette (`#00652C` / `#79DB8D` Tahoe Emerald, `#AC3400` / `#FD6B36` Burnt Amber, `#97344A` Sierra Berry, `#F8F9FA`..`#E1E3E4` Studio Light, `#111415`..`#E1E3E4` Dark Glass) across both the Studio UI and native Direct2D desktop overlays.
  - Interactive 6-app preview window manager (`Finder`, `Rust Terminal`, `Safari`, `Notes`, `System Settings` with live `Wi-Fi / Bluetooth / Sound / Dock` tabs, and `GlassForge`), clickable Menu Bar icons + Control Center Quick-Settings popover, and upgraded two-phase Magic Lamp preview animation.

## Core Features (v2.0 Series)

- **Complete 5-Screen Studio Workbench**:
  1. **Workbench** — Rust Backend Service live PID/RAM telemetry, DLL Injector with target host process selector (`explorer.exe` / `dwm.exe`), Desktop Modules, 3 Presets, **Single / Multi-Window Live Preview** with interactive **Magic Lamp (Genie) & Scale minimize animations**, **macOS Dock Customization**, and **Theme & Appearance**.
  2. **`dwm_glass.dll` Detail Inspector** — Live DWM export hook switches (`DwmEnableBlurBehindWindow`, `DwmSetWindowAttribute`, `NtDCompositionCreateVisual`, `SetWindowCompositionAttribute`), Kawase Blur Passes & Specular Rim Intensity sliders, per-DLL Reload/Verify/Eject, and live IPC Event Stream.
  3. **`tahoe_dock.dll` Detail Inspector** — Live taskbar/shell hook switches, Genie Mesh Subdivisions & Hover Wave Peak Scale (`1.10×–1.75×`) sliders, and per-DLL Reload/Verify/Test/Eject.
  4. **`menubar_hook.dll` Detail Inspector** — Live menu bar/tray hook switches, Menu Bar Blur Radius & Tray Icon Spacing sliders, Tray Manager shortcut, and per-DLL Reload/Verify/Eject.
  5. **System Tray & Quick Toggles Manager** — Choose which Windows 11 tray icons appear in the Tahoe menu bar (GlassForge, Wi-Fi 6E, Volume, Windows Security, OneDrive, Bluetooth), Monochrome & Auto-Collapse Overflow controls, Tray Icon Spacing, and interactive Quick Toggle Panel preview.
- **Real Desktop Upgrades**:
  - **Bottom / Left / Right Tahoe Dock** with dynamic icon size (`32–52 px`), configurable wave hover magnification (`1.10×–1.75×`), and true edge-triggered **Auto-Hide**.
  - **System Accent Colors** (Tahoe Emerald, Burnt Amber, Sierra Berry, Graphite), **Appearance Modes** (Light / Dark / Auto), and **Reduce Transparency (Contrast Boost)**.
  - **Bridged System Tray Strip** & upgraded **Quick Controls Control Center** (`Liquid Glass`, `Tahoe Dock`, `Menu Bar`, `Focus Mode`, `Backdrop Blur`, and preset strip) in the live desktop Top Menu Bar.
  - **Global Hotkeys**: **`Ctrl + Alt + G`** opens/focuses GlassForge Studio from anywhere; **`Ctrl + Alt + Shift + R`** restores the native Windows 11 taskbar immediately.

## Architecture

| Binary | Role |
| --- | --- |
| `GlassForge.exe` | 5-screen Studio UI (WebView2 + `tao`/`wry`), live multi-window preview, real-time IPC bridge, config persistence, single-instance guard, and global hotkeys (`Ctrl+Alt+G` / `Ctrl+Alt+Shift+R`). |
| `dwm_glass.dll` | System-wide DWM Liquid Glass compositor with per-export hook mask, Kawase blur tiering, specular accent rim, `SetWinEventHook`, and clean restoration. |
| `tahoe_dock.dll` | Complete Windows 11 taskbar hider (`Shell_TrayWnd` + `Shell_SecondaryTrayWnd` + Explorer watchdog) and Direct2D/DWM Acrylic floating Tahoe Dock supporting Bottom/Left/Right edges, dynamic sizing, hover magnification, and auto-hide. |
| `menubar_hook.dll` | Full-bleed transparent macOS Tahoe top menu bar with live active foreground app tracking, bridged 6-icon system tray strip, real clock/Wi-Fi/battery status, and Quick Controls Control Center popover. |

## Quick Start

1. Download `GlassForge-v2.0.1-win64.zip` from [GitHub Releases](https://github.com/Salman89007/GlassForge/releases).
2. Extract all files (`GlassForge.exe`, `dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`) into one folder.
3. Run **`GlassForge.exe`** and click **Apply Tahoe Glass**.

### CLI Flags

- `GlassForge.exe` — Opens GlassForge Studio.
- `GlassForge.exe --apply` — Opens GlassForge Studio and immediately applies Tahoe Liquid Glass.
- `GlassForge.exe --restore` — Immediately restores the native Windows 11 taskbar and exits.
- `GlassForge.exe --verify-only` — Verifies SHA-256 and ABI v2 exports for all 3 hook DLLs and exits (`0` on success).

## Building from Source

Requires Rust (MSVC toolchain `x86_64-pc-windows-msvc`) on Windows 11:

```powershell
cargo build --workspace --release
```

## License

MIT License — Copyright (c) 2026 Salman89007.
