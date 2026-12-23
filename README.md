# GlassForge v3.0.0

**Authentic macOS Desktop & Liquid Glass for Windows 11** — written in pure Rust.

GlassForge completely hides the native Windows 11 taskbar across primary and secondary monitors and transforms the Windows 11 desktop into a pixel-accurate, GPU-composited **macOS desktop experience**: frosted translucent macOS Menu Bar (with Tahoe Clear option), vector Apple logo & dynamic active app menus, **macOS Control Center** with live Core Audio volume & DDC/CI display sliders and Bluetooth sub-page, slide-in **Notification Center & Widgets** (Weather, 4-ring Batteries/System, Calendar, live Analog Clock), real **About This Mac** hardware dialog, upgraded **Spotlight Search** with live calculator & unit/currency converter + real installed app/file search, **Floating Dock** with authentic Finder/Launchpad/Downloads/Trash icons, animated **Downloads Curved Fan / Grid / List Stack**, full-screen **Launchpad**, **Stage Manager**, **Mission Control** Exposé, **`Cmd+Tab` App Switcher**, and **macOS Window Tiling**.

## What's New in v3.0.0 (Authentic macOS Desktop Overhaul · ABI v4)

- **In-Place Wi-Fi, Bluetooth, Sound & Battery Controls (`menubar_hook.dll` + `glassforge-common`)**:
  - **Zero Windows Settings redirects** from top-bar popovers or Control Center:
    - **Wi-Fi**: Live WinRT Radio (`Windows.Devices.Radios`) ON/OFF switch + `wlanapi.dll` nearby/saved network list with signal arcs, padlock icon, click-to-connect/disconnect, and in-place network scan.
    - **Bluetooth**: Live WinRT Radio ON/OFF switch + `BluetoothAPIs.dll` paired device list with headphones/device glyphs and in-place Audio/HID connect/disconnect.
    - **Sound**: Tahoe 26 pill-thumb slider (drag or scroll), clickable mute toggle with slash indicator, and live Core Audio / `IPolicyConfig` output device switching.
    - **Battery**: Live battery/memory telemetry and in-place **Low Power Dim** toggle.
- **Authentic macOS Menu Bar & Control Center (`menubar_hook.dll`)**:
  - Frosted translucent macOS Menu Bar default (with 1-click **Tahoe Clear** borderless option), vector Apple logo silhouette, dynamic bold Active App menu (`About <App>`, `Hide <App>`, `Quit <App>`), full Apple Menu, seamless hover-gliding across `File Edit View Go Window Help`, and real `Window` tiling commands (`Tile Left`, `Tile Right`, `Center`, `Fill`).
  - Live status icons (Wi-Fi off slash, Bluetooth active side-dots, muted speaker slash, Battery capsule, Spotlight, Control Center, Siri orb, clickable Date & Time).
  - **macOS Classic** and **Tahoe 26 Modular** Control Center layouts with in-place **Wi-Fi**, **Bluetooth**, and **Sound Output** sub-pages, white active Bluetooth/AirDrop orbs, pill-thumb **Display** & **Sound** sliders, and **Now Playing** media controls.
- **Slide-In Notification Center & Widgets (`menubar_hook.dll`)**:
  - Opens from the top-right Date & Time or `Ctrl+Alt+N` with a translucent notification card + `Clear`, atmospheric Weather widget, 4-ring Batteries & System telemetry gauges, Calendar tile, and a live ticking Analog Clock with an orange second hand.
- **Real `About This Mac` Info Dialog (`menubar_hook.dll`)**:
  - Frosted macOS glass dialog displaying real CPU model, total physical RAM, Windows build/edition, active display resolution, and user account.
- **Upgraded Spotlight Search (`menubar_hook.dll`)**:
  - Compact stadium Liquid Glass pill flanked by 4 floating circular quick-mode orbs (`Apps`, `Files`, `Actions`, `Calc`), expanding smoothly into a unified sheet (`Ctrl+Alt+Space`) with real pure-Rust arithmetic & unit/currency conversions (`12 kg to pounds`, `72 f to c`, `(128+64)*3`, `15% of 240`, `100 usd to eur`), real Start Menu installed app discovery, Desktop/Downloads/Documents file search, inline System Settings toggles, split preview pane, and Google Web Search fallback.
- **macOS 26 Tahoe Floating Dock, Downloads Stack & Apps Card (`tahoe_dock.dll`)**:
  - Concentric Liquid Glass capsule geometry (`icon_radius + side_padding`), ultra-clear live Acrylic backdrop refraction, 3-layer specular bevel rim with lower caustic line, cursor-tracking specular highlight, asymmetric running-dot margin, dual dividers (pinned | running | utilities), tactile click-press feedback, and stadium-capsule tooltips with Bezier-filleted pointer nub.
  - Authentic macOS 26 Tahoe icons across all 4 styles (**Default**, **Dark**, **Clear**, **Tinted**): two-tone **Finder**, pearl-white **Apps** (search pill + 2×3 mini tiles), frameless obsidian **Terminal**, 18-tooth brushed **System Settings**, smooth matte cylindrical **Trash** dynamically reflecting Recycle Bin state, and unified Liquid Glass squircle containers for third-party Windows apps.
  - **Downloads Folder Stack** with animated **Curved Fan**, **Grid**, and **List** views showing real files from your `Downloads` folder, plus custom Liquid Glass right-click context menus.
  - **Floating Applications Card (`Ctrl+Alt+L`)**: Centered 5×3 categorized Liquid Glass sheet with integrated search bar and paging.
- **macOS Multitasking Suite (`tahoe_dock.dll` + `glassforge-common`)**:
  - **Stage Manager (`Ctrl+Alt+S`)**: Live left-edge background window thumbnail strip with click-to-focus.
  - **Mission Control (`Ctrl+Alt+Up`)**: Full-screen Exposé overview of all open windows + `Desktop 1` Spaces bar.
  - **App Switcher (`Ctrl+Alt+Tab`)**: Centered frosted pill switcher displaying large running application icons.
  - **Window Tiling (`Ctrl+Alt+Left / Right / C / F`)**: Instant macOS Left/Right half tiling, Center, and Fill.
- **Warm macOS Mesh Wallpaper (`assets/macos_mesh.jpg`)**:
  - Sculptural cobalt-blue, soft lavender, and golden-peach mesh gradient wallpaper bundled for Studio Preview and optional 1-click desktop wallpaper apply (with automatic restoration of your original wallpaper on `--restore`).

## Global Hotkeys

| Shortcut | Action |
| --- | --- |
| `Ctrl + Alt + Space` | Toggle Spotlight Search (Calculator, Units, Apps, Files, Web) |
| `Ctrl + Alt + L` | Toggle Full-Screen Launchpad |
| `Ctrl + Alt + Up` | Toggle Mission Control (Exposé) |
| `Ctrl + Alt + A` | Open `Cmd+Tab` Frosted App Switcher Pill |
| `Ctrl + Alt + S` | Toggle Stage Manager |
| `Ctrl + Alt + N` | Toggle Notification Center & Widgets |
| `Ctrl + Alt + Left / Right` | Tile Active Window Left / Right |
| `Ctrl + Alt + C / F` | Center / Fill Active Window |
| `Ctrl + Alt + G` | Open / Focus GlassForge Studio |
| `Ctrl + Alt + Shift + R` | Immediately Restore Native Windows 11 Desktop & Wallpaper |

## Architecture (ABI v4)

| Binary | Role |
| --- | --- |
| `GlassForge.exe` | 5-screen macOS Studio UI (WebView2 + `tao`/`wry`), live interactive desktop preview (Mesh/Wave/Alpine wallpapers, Control Center, Notification Center, Launchpad, Downloads Fan Stack, Stage Manager, Spotlight math), config persistence, single-instance guard, wallpaper sync/restore, and global hotkeys. |
| `dwm_glass.dll` | System-wide DWM Liquid Glass compositor with per-export hook mask, Kawase blur tiering, specular accent rim, `SetWinEventHook` work-area fitting (preserving Windows 11 desktop context menus), and clean restoration. |
| `tahoe_dock.dll` | Complete Windows 11 taskbar hider (`Shell_TrayWnd` + `Shell_SecondaryTrayWnd` + Explorer watchdog), two-layer anti-aliased Floating Dock, Downloads Curved Fan/Grid/List Stack, custom Liquid Glass right-click menus, full-screen Launchpad, Stage Manager, Mission Control Exposé, `Cmd+Tab` App Switcher, and bilinear Magic Lamp (Genie) / Scale minimize animations. |
| `menubar_hook.dll` | Authentic macOS Top AppBar Menu Bar (Frosted + Tahoe Clear), custom Liquid Glass dropdowns & Wi-Fi/Bluetooth/Battery/Volume popovers, macOS Classic & Tahoe Modular Control Center, slide-in Notification Center & Widgets, `About This Mac` dialog, and upgraded Spotlight Search with pure-Rust math/unit engine. |

## Quick Start

1. Download `GlassForge-v3.0.0-win64.zip` from [GitHub Releases](https://github.com/Salman89007/GlassForge/releases).
2. Extract all files (`GlassForge.exe`, `dwm_glass.dll`, `tahoe_dock.dll`, `menubar_hook.dll`) into one folder.
3. Run **`GlassForge.exe`** and click **Apply macOS Glass**.

### CLI Flags

- `GlassForge.exe` — Opens GlassForge Studio.
- `GlassForge.exe --apply` — Opens GlassForge Studio and immediately applies the macOS desktop experience.
- `GlassForge.exe --restore` — Immediately restores the native Windows 11 taskbar, DWM defaults, and original desktop wallpaper, then exits.
- `GlassForge.exe --verify-only` — Verifies SHA-256 and ABI v4 exports for all 3 hook DLLs and exits (`0` on success).

## Building from Source

Requires Rust (MSVC toolchain `x86_64-pc-windows-msvc`) on Windows 11:

```powershell
cargo test --workspace
cargo build --workspace --release
```

## License

MIT License — Copyright (c) 2026 Salman89007.
