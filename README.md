# GlassForge v2.1.0

**Windows 11 to macOS Tahoe 26 Liquid Glass** — written in pure Rust.

GlassForge completely hides the native Windows 11 taskbar across primary and secondary monitors and replaces the Windows desktop chrome with an authentic, GPU-composited **macOS Tahoe 26 Liquid Glass** environment: a completely transparent borderless Top Menu Bar with custom Liquid Glass dropdown menus and Wi-Fi popover, a **Modular Floating Control Center** (zero enclosing outer box—independent floating Liquid Glass capsules & orbs), **Tahoe 26 Liquid Glass Spotlight** with 4 floating circular mode orbs & expandable Applications grid, a two-layer anti-aliased **Liquid Glass Floating Dock** with unclipped hover magnification, dynamic pill widening, launch bounce, downward-tail tooltips, 4 icon styles (`Default`, `Dark`, `Clear`, `Tinted`), and silky 60 FPS Magic Lamp (Genie) minimize/restore animations.

## What's New in v2.1.0 (macOS Tahoe 26 Liquid Glass Overhaul · ABI v3)

- **Completely Transparent Borderless Tahoe 26 Menu Bar & Custom Liquid Glass Menus (`menubar_hook.dll`)**:
  - Borderless transparent Menu Bar (`UpdateLayeredWindow`) with soft legibility shadow and subtle top vignette feather (`Tahoe Clear` default + `Frosted` toggle), smooth 60 FPS pill hover highlights, `File Edit View Go Window Help`, bridged tray strip, and macOS Tahoe date+time format (`Thu Jun 12  2:56 PM`).
  - Custom `UpdateLayeredWindow` **Liquid Glass Dropdown Menus** and **Tahoe 26 Wi-Fi Popover** with blurred live desktop backdrop, slide+fade entrance animation, crisp checkmarks, and accent pill selection.
- **Modular Floating Liquid Glass Control Center (`menubar_hook.dll`)**:
  - Authentic macOS Tahoe 26 layout with **no enclosing container box**—each control floats independently with live blurred desktop backdrop clipped per capsule/orb: Wi-Fi capsule pill, pearl-glass Bluetooth & Liquid Glass orbs, Tahoe Preset tall glass card, Focus pill + Dock & Menu Bar style orbs, smoothly draggable Backdrop Blur & Glass Opacity sliders with glowing white pill thumb knobs, 4 circular quick-action orbs, and `Edit Controls`.
- **Tahoe 26 Liquid Glass Spotlight (`Ctrl+Alt+Space`)**:
  - Floating Liquid Glass search pill alongside 4 circular vector mode orbs (`Applications`, `Files`, `Liquid Glass`, `System`) that smoothly expand into a translucent categorized Applications & command grid with full keyboard filtering and navigation.
- **Two-Layer Anti-Aliased Liquid Glass Floating Dock (`tahoe_dock.dll`)**:
  - Live 144Hz GPU Acrylic backdrop cleanly inset behind a 32bpp `UpdateLayeredWindow` Direct2D foreground with 46px upward headroom—zero jagged rounded corners, unclipped hover magnification rising above the Dock rim, smooth dynamic pill widening, damped-spring launch bounce, downward-tail frosted `DockTooltip` tracking magnified icons, and 60 FPS auto-hide (off by default, matching Tahoe 26).
  - **4 macOS Tahoe 26 Icon & Widget Styles**: `Default`, `Dark`, `Clear`, and `Tinted` rendered live across both the real Dock icons and Studio preview widgets/icons.
  - Upgraded **Magic Lamp (Genie)** and **Scale** minimize/restore animations with smooth sub-pixel linear sampling and curved specular rim highlights.
- **Tahoe 26 Studio Workbench (`GlassForge.exe`)**:
  - Authentic **Tahoe Wave** liquid glass wallpaper (`tahoe_wave.jpg`, plus `Alpine` switcher), Tahoe Blue (`#007AFF`) primary accent + 6 Tahoe accent swatches (`Blue`, `Emerald`, `Purple`, `Pink`, `Amber`, `Graphite`), 4-tile Icon & Widget Style selector, transparent/frosted Menu Bar toggle, single-row header fitting the entire live interactive Desktop Preview above the fold, and interactive preview Apple Menu, Wi-Fi popover, Modular Control Center, Spotlight + 4 Orbs, and adaptive Desktop Widgets.

## Core Features

- **Complete 5-Screen Studio Workbench**:
  1. **Workbench** — Rust Backend Service live PID/RAM telemetry, DLL Injector (`explorer.exe` / `dwm.exe`), Desktop Modules, 3 Presets (`Clear Glass`, `Tinted Mist`, `Midnight Glass`), **Live Tahoe 26 Desktop Preview** (`Tahoe Wave`/`Alpine`, `Desktop`/`Windows`, interactive Menu Bar, Control Center, Spotlight, Widgets, and Genie/Scale animations), **Desktop & Dock Customization**, and **Tahoe 26 Appearance**.
  2. **`dwm_glass.dll` Detail Inspector** — Live DWM export hook switches, Kawase Blur Passes & Specular Rim Intensity sliders, per-DLL Reload/Verify/Eject, and live IPC Event Stream.
  3. **`tahoe_dock.dll` Detail Inspector** — Live taskbar/shell hook switches, Genie Mesh Subdivisions & Hover Wave Peak Scale (`1.10×–1.75×`) sliders, and per-DLL Reload/Verify/Test/Eject.
  4. **`menubar_hook.dll` Detail Inspector** — Live menu bar/tray hook switches, Menu Bar Blur Radius & Tray Icon Spacing sliders, Tray Manager shortcut, and per-DLL Reload/Verify/Eject.
  5. **Menu Bar & Modular Control Center Manager** — Choose which Windows 11 tray icons appear in the Tahoe 26 Menu Bar (GlassForge, Wi-Fi 6E, Volume, Windows Security, OneDrive, Bluetooth), Monochrome & Auto-Collapse Overflow controls, Tray Icon Spacing, and interactive Modular Control Center preview.
- **Global Hotkeys**:
  - **`Ctrl + Alt + G`** — Open/focus GlassForge Studio from anywhere.
  - **`Ctrl + Alt + Space`** — Toggle Tahoe 26 Liquid Glass Spotlight & Applications launcher.
  - **`Ctrl + Alt + Shift + R`** — Immediately restore the native Windows 11 taskbar and DWM defaults.

## Architecture (ABI v3)

| Binary | Role |
| --- | --- |
| `GlassForge.exe` | 5-screen Tahoe 26 Studio UI (WebView2 + `tao`/`wry`), live interactive preview, real-time IPC bridge, config persistence, single-instance guard, and global hotkeys (`Ctrl+Alt+G`, `Ctrl+Alt+Space`, `Ctrl+Alt+Shift+R`). |
| `dwm_glass.dll` | System-wide DWM Liquid Glass compositor with per-export hook mask, Kawase blur tiering, Tahoe 26 specular accent rim, `SetWinEventHook` work-area fitting (preserving desktop context menus), and clean restoration. |
| `tahoe_dock.dll` | Complete Windows 11 taskbar hider (`Shell_TrayWnd` + `Shell_SecondaryTrayWnd` + Explorer watchdog) and two-layer anti-aliased Liquid Glass Floating Dock supporting Bottom/Left/Right edges, 4 icon styles, unclipped hover magnification, launch bounce, pointer-tail tooltips, Genie/Scale animations, and auto-hide. |
| `menubar_hook.dll` | Completely transparent borderless macOS Tahoe 26 Top AppBar Menu Bar, custom Liquid Glass dropdown menus & Wi-Fi popover, Modular Floating Control Center, Liquid Glass Spotlight + 4 circular orbs, and bridged 6-icon system tray strip. |

## Quick Start

1. Download `GlassForge-v2.1.0-win64.zip` from [GitHub Releases](https://github.com/Salman89007/GlassForge/releases).
2. Extract all files (`GlassForge.exe`, `dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`) into one folder.
3. Run **`GlassForge.exe`** and click **Apply Tahoe 26 Glass**.

### CLI Flags

- `GlassForge.exe` — Opens GlassForge Studio.
- `GlassForge.exe --apply` — Opens GlassForge Studio and immediately applies Tahoe 26 Liquid Glass.
- `GlassForge.exe --restore` — Immediately restores the native Windows 11 taskbar and exits.
- `GlassForge.exe --verify-only` — Verifies SHA-256 and ABI v3 exports for all 3 hook DLLs and exits (`0` on success).

## Building from Source

Requires Rust (MSVC toolchain `x86_64-pc-windows-msvc`) on Windows 11:

```powershell
cargo test --workspace
cargo build --workspace --release
```

## License

MIT License — Copyright (c) 2026 Salman89007.
