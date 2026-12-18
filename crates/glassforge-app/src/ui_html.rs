use crate::ui_css::STUDIO_CSS;
use crate::ui_script::STUDIO_JS;

pub const WALLPAPER_PNG: &[u8] = include_bytes!("../../../assets/tahoe_wallpaper.png");

const SVG_LAYERS: &str = r##"<svg class="icon-svg icon-lg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg>"##;
const SVG_BACK: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/></svg>"##;
const SVG_BOLT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>"##;
const SVG_SPARKLE: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 5.8L20 10.7l-5.8 1.9L12 18.5l-1.9-5.9L4 10.7l6.1-1.9L12 3z"/><path d="M5 3v4"/><path d="M19 17v4"/><path d="M3 5h4"/><path d="M17 19h4"/></svg>"##;
const SVG_TUNE: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="4" y1="21" x2="4" y2="14"/><line x1="4" y1="10" x2="4" y2="3"/><line x1="12" y1="21" x2="12" y2="12"/><line x1="12" y1="8" x2="12" y2="3"/><line x1="20" y1="21" x2="20" y2="16"/><line x1="20" y1="12" x2="20" y2="3"/></svg>"##;
const SVG_REFRESH: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>"##;
const SVG_SHIELD: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="m9 12 2 2 4-4"/></svg>"##;
const SVG_EJECT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 5 5 14 19 14 12 5"/><line x1="5" y1="19" x2="19" y2="19"/></svg>"##;
const SVG_WIFI: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><line x1="12" y1="20" x2="12.01" y2="20"/></svg>"##;
const SVG_VOL: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>"##;
const SVG_CLOUD: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 10h-1.26A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10z"/></svg>"##;
const SVG_BT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5"/></svg>"##;
const SVG_MEM: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/></svg>"##;
const SVG_DOCK: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="3" y1="15" x2="21" y2="15"/></svg>"##;
const SVG_BAR: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="2"/><line x1="3" y1="9" x2="21" y2="9"/></svg>"##;

pub fn build_studio_html() -> String {
    let mut html = String::with_capacity(48 * 1024);
    html.push_str(r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>GlassForge — Windows 11 to macOS Tahoe Liquid Glass</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link href="https://fonts.googleapis.com/css2?family=Manrope:wght@600;700&family=Instrument+Sans:wght@400;500;600&family=Fira+Code:wght@500&display=swap" rel="stylesheet">
  <style>"##);
    html.push_str(STUDIO_CSS);
    html.push_str(r##"</style>
</head>
<body>
"##);

    // =========================================================================
    // VIEW 1: WORKBENCH (glassforge_windows_11_to_macos_tahoe)
    // =========================================================================
    html.push_str(&format!(r##"
<div id="view-workbench" class="view-page active">
  <header class="studio-header">
    <div class="header-inner">
      <div class="brand-group">
        <div class="brand-icon">{SVG_LAYERS}</div>
        <div class="brand-text">
          <div class="brand-title-row">
            <h1 class="brand-title">GlassForge</h1>
            <span id="env-badge" class="env-pill">v2.0.1 · Rust · Native DWM · Win11</span>
          </div>
          <p class="brand-subtitle">macOS Tahoe Liquid Glass compositor &amp; DWM shell bridge</p>
        </div>
      </div>

      <div class="header-actions">
        <span id="master-status-badge" role="status" class="status-badge">
          <span class="status-dot"></span>
          <span id="master-status-text">3/3 DLLs Verified · 1.2 ms</span>
        </span>
        <button type="button" data-nav="tray" class="btn btn-soft btn-sm" title="System Tray &amp; Quick Toggles">
          {SVG_TUNE}
          <span>Tray &amp; Toggles</span>
        </button>
        <button id="btn-restore" type="button" class="btn btn-secondary" title="Restores native Windows 11 taskbar and DWM defaults (Ctrl+Alt+Shift+R)">
          <span>Restore Win11 Shell</span>
        </button>
        <button id="btn-apply" type="button" class="btn btn-primary">
          {SVG_SPARKLE}
          <span id="btn-apply-label">Apply Tahoe Glass</span>
        </button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl workbench-grid">
      <!-- Left Column -->
      <aside class="col-stack">
        <!-- Rust Backend Service Card -->
        <article class="card card-compact">
          <header class="card-header-center">
            <div class="row-gap-sm">
              <span class="text-primary">{SVG_MEM}</span>
              <h2 class="title-md">Rust Backend Service</h2>
            </div>
            <span class="status-badge"><span class="status-dot"></span><span id="daemon-status-text">Running</span></span>
          </header>
          <div class="service-box">
            <div class="dll-meta">
              <span class="mono-sm">GlassForge.exe</span>
              <span id="daemon-pid-text" class="mono-sm body-sm">PID 4812 · 14.2 MB · Native IPC</span>
            </div>
            <button id="btn-restart-daemon" type="button" class="btn btn-secondary btn-xs">
              {SVG_REFRESH}<span>Restart</span>
            </button>
          </div>
        </article>

        <!-- DLL Injector Card -->
        <article class="card">
          <header class="card-header">
            <div>
              <h2 class="title-md">DLL Injector</h2>
              <p class="body-sm">Win32 &amp; DWM shell hook injection</p>
            </div>
            <span class="arch-badge">x64</span>
          </header>

          <label class="section-stack" style="gap:4px;">
            <span class="label-sm">Target Host Process</span>
            <select id="injector-target" class="select-input">
              <option value="all">explorer.exe + dwm.exe (All Hosts)</option>
              <option id="opt-explorer" value="explorer">explorer.exe</option>
              <option id="opt-dwm" value="dwm">dwm.exe</option>
            </select>
          </label>

          <div class="section-stack">
            <a href="#" data-nav="dll-dwm" class="dll-row dll-link" title="Inspect dwm_glass.dll exports &amp; shader tuning">
              <div class="dll-meta">
                <span class="mono-sm">dwm_glass.dll</span>
                <span class="body-sm">DirectComposition blur &amp; corners</span>
              </div>
              <span id="dll-status-0" class="dll-chip">Verified · 0.8 ms</span>
            </a>
            <a href="#" data-nav="dll-dock" class="dll-row dll-link" title="Inspect tahoe_dock.dll taskbar hooks &amp; Magic Lamp">
              <div class="dll-meta">
                <span class="mono-sm">tahoe_dock.dll</span>
                <span class="body-sm">Classic Tahoe dock &amp; taskbar hook</span>
              </div>
              <span id="dll-status-1" class="dll-chip">Verified · 0.3 ms</span>
            </a>
            <a href="#" data-nav="dll-menubar" class="dll-row dll-link" title="Inspect menubar_hook.dll top bar &amp; tray bridge">
              <div class="dll-meta">
                <span class="mono-sm">menubar_hook.dll</span>
                <span class="body-sm">Transparent top bar &amp; tray bridge</span>
              </div>
              <span id="dll-status-2" class="dll-chip">Verified · 0.1 ms</span>
            </a>
          </div>

          <footer class="card-footer">
            <span id="verify-note" class="mono-sm body-sm">SHA-256 OK</span>
            <div class="row-gap-xs">
              <button id="btn-verify" type="button" class="btn btn-secondary btn-xs"><span>Verify</span></button>
              <button id="btn-inject" type="button" class="btn btn-primary btn-xs">{SVG_BOLT}<span id="btn-inject-label">Inject DLLs</span></button>
            </div>
          </footer>
        </article>

        <!-- Desktop Modules -->
        <section class="section-stack" aria-label="Desktop modules">
          <h2 class="title-md" style="padding:0 4px;">Desktop Modules</h2>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Liquid Glass Windows</span><span class="body-sm">Refractive backdrop &amp; specular rim</span></div>
            <button id="switch-windows" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Transparent Menu Bar</span><span class="body-sm">Full-bleed Tahoe top bar &amp; controls</span></div>
            <button id="switch-menubar" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Tahoe Floating Dock</span><span class="body-sm">Replaces Win11 taskbar with glass dock</span></div>
            <button id="switch-dock" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Clear Glass App Icons</span><span class="body-sm">Uniform rounded-square glass icons</span></div>
            <button id="switch-icons" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
        </section>
      </aside>

      <!-- Right Column -->
      <section class="col-stack">
        <!-- 3 Profile Presets -->
        <div class="grid-3">
          <div role="button" tabindex="0" data-preset="clear" class="preset-card active">
            <header class="row-between"><h3 class="title-md">Clear Glass</h3><span class="preset-badge">Active</span></header>
            <p class="body-sm">All-clear translucent layers with bright specular edges.</p>
          </div>
          <div role="button" tabindex="0" data-preset="tinted" class="preset-card">
            <header class="row-between"><h3 class="title-md">Tinted Mist</h3><span class="preset-badge">Select</span></header>
            <p class="body-sm">Wallpaper-sampled emerald tint for higher text legibility.</p>
          </div>
          <div role="button" tabindex="0" data-preset="midnight" class="preset-card">
            <header class="row-between"><h3 class="title-md">Midnight Glass</h3><span class="preset-badge">Select</span></header>
            <p class="body-sm">Deep smoked glass with crisp rim highlights for night work.</p>
          </div>
        </div>

        <!-- Live Windows 11 Desktop Preview -->
        <div class="card card-compact">
          <div class="row-between" style="flex-wrap:wrap;">
            <div class="row-gap-sm text-primary">
              <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
              <h2 class="title-md">Live Windows 11 Desktop Preview</h2>
            </div>
            <div class="row-gap-sm">
              <div class="seg-group" role="group" aria-label="Preview window mode">
                <button id="btn-mode-single" type="button" class="seg-btn">Single</button>
                <button id="btn-mode-multi" type="button" class="seg-btn active">Multi-Window</button>
              </div>
              <span id="preview-meta" class="mono-sm body-sm">1920×1080 · Clear Glass · 28 px blur</span>
            </div>
          </div>

          <div id="desktop-stage" class="desktop-stage">
            <img src="/wallpaper.png" alt="Lake Tahoe alpine wallpaper" class="stage-wallpaper">

            <!-- Preview Menu Bar (Interactive Wi-Fi, Bluetooth, Sound & Control Center) -->
            <div id="preview-menubar" class="preview-menubar">
              <div class="mb-left">
                <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>
                <span class="mb-app">Finder</span><span>File</span><span>Edit</span><span>View</span><span>Window</span>
              </div>
              <div class="mb-right">
                <button id="menubar-btn-wifi" type="button" class="mb-icon-btn" title="Wi-Fi Settings" aria-label="Open Wi-Fi in System Settings"><span id="menubar-icon-wifi">{SVG_WIFI}</span></button>
                <button id="menubar-btn-bluetooth" type="button" class="mb-icon-btn" title="Bluetooth Settings" aria-label="Open Bluetooth in System Settings"><span id="menubar-icon-bluetooth">{SVG_BT}</span></button>
                <button id="menubar-btn-sound" type="button" class="mb-icon-btn" title="Sound Settings" aria-label="Open Sound in System Settings"><span id="menubar-icon-sound">{SVG_VOL}</span></button>
                <button id="menubar-btn-control-center" type="button" class="mb-icon-btn" title="Control Center" aria-label="Toggle Control Center Popover" aria-expanded="false">{SVG_TUNE}</button>
                <span id="preview-clock" style="margin-left:2px;">Fri 12:21 PM</span>
              </div>
            </div>

            <!-- Control Center Quick-Settings Popover -->
            <div id="menubar-cc-popover" class="hidden mb-cc-popover tahoe-glass-surface" role="dialog" aria-label="Control Center">
              <div class="row-between" style="padding:0 2px;">
                <span class="label-sm" style="color:inherit;font-weight:600;">Control Center</span>
                <span class="mono-sm text-primary">Tahoe</span>
              </div>
              <div class="pop-tiles">
                <button id="popover-btn-wifi" type="button" class="pop-tile">
                  <span id="popover-icon-wifi" class="text-primary">{SVG_WIFI}</span>
                  <span id="popover-label-wifi" class="label-sm truncate" style="color:inherit;width:100%;text-align:left;">Studio 6E</span>
                </button>
                <button id="popover-btn-bluetooth" type="button" class="pop-tile">
                  <span id="popover-icon-bluetooth" class="text-primary">{SVG_BT}</span>
                  <span id="popover-label-bluetooth" class="label-sm truncate" style="color:inherit;width:100%;text-align:left;">Connected</span>
                </button>
                <button id="popover-btn-sound" type="button" class="pop-tile">
                  <span id="popover-icon-sound" class="text-primary">{SVG_VOL}</span>
                  <span id="popover-label-sound" class="label-sm truncate" style="color:inherit;width:100%;text-align:left;">72 %</span>
                </button>
              </div>
              <button id="popover-btn-settings" type="button" class="pop-settings-btn">
                <span>Open System Settings…</span>
                <span>→</span>
              </button>
            </div>

            <!-- Auto-fit 6-App Floating Windows Area -->
            <div id="preview-windows-area" class="stage-windows">
              <!-- 1. Tahoe Finder Window -->
              <div id="preview-window" class="tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close" type="button" class="tl tl-r" title="Close Tahoe Workspace" aria-label="Close Tahoe Workspace">×</button>
                    <button id="btn-preview-minimize" type="button" class="tl tl-y" title="Minimize to Dock (Magic Lamp)" aria-label="Minimize Tahoe Workspace">−</button>
                    <button id="btn-preview-maximize" type="button" class="tl tl-g" title="Maximize / Restore Tahoe Workspace" aria-label="Maximize or Restore Tahoe Workspace">+</button>
                  </div>
                  <span class="truncate">Tahoe Workspace</span>
                  <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
                </div>
                <div class="win-body">
                  <div class="win-sidebar">
                    <span class="sb-heading">Favorites</span>
                    <div class="sb-item active"><span class="text-primary">▸</span><span>Projects</span></div>
                    <div class="sb-item"><span>›_</span><span>Rust Crates</span></div>
                    <div class="sb-item"><span>⊞</span><span>Hook DLLs</span></div>
                  </div>
                  <div class="win-content">
                    <div class="row-between"><span class="title-md truncate" style="color:inherit;">glassforge-win11</span><span class="mono-sm">Cargo.toml</span></div>
                    <div class="crate-grid">
                      <div class="crate-tile">
                        <span class="text-primary">{SVG_MEM}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">dwm_glass</span><span id="preview-dwm-ms" class="crate-sub">0.8 ms</span></div>
                      </div>
                      <div class="crate-tile">
                        <span class="text-secondary">{SVG_DOCK}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">tahoe_dock</span><span class="crate-sub">144 Hz</span></div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- 2. Rust Terminal Window -->
              <div id="preview-window-terminal" class="tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-terminal" type="button" class="tl tl-r" title="Close Rust Terminal" aria-label="Close Rust Terminal">×</button>
                    <button id="btn-preview-minimize-terminal" type="button" class="tl tl-y" title="Minimize Rust Terminal (Magic Lamp)" aria-label="Minimize Rust Terminal">−</button>
                    <button id="btn-preview-maximize-terminal" type="button" class="tl tl-g" title="Maximize / Restore Rust Terminal" aria-label="Maximize or Restore Rust Terminal">+</button>
                  </div>
                  <span class="truncate">Rust Terminal</span>
                  <span class="mono-sm" style="opacity:0.75;">pwsh</span>
                </div>
                <div class="term-body">
                  <span class="text-primary truncate">$ cargo build --release</span>
                  <span class="truncate" style="opacity:0.75;">Compiling glassforge v2.0.1</span>
                  <span class="truncate">dwm_glass.dll · 0.8 ms</span>
                  <span class="truncate">tahoe_dock.dll · 0.3 ms</span>
                  <span class="text-primary truncate">Magic Lamp mesh armed (144 Hz)</span>
                </div>
              </div>

              <!-- 3. Safari Window (Opened from Dock) -->
              <div id="preview-window-safari" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-safari" type="button" class="tl tl-r" title="Close Safari" aria-label="Close Safari">×</button>
                    <button id="btn-preview-minimize-safari" type="button" class="tl tl-y" title="Minimize Safari (Magic Lamp)" aria-label="Minimize Safari">−</button>
                    <button id="btn-preview-maximize-safari" type="button" class="tl tl-g" title="Maximize / Restore Safari" aria-label="Maximize or Restore Safari">+</button>
                  </div>
                  <span class="truncate">Safari</span>
                  <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>
                </div>
                <div class="win-pane">
                  <div class="url-bar truncate">glassforge.dev/tahoe-docs</div>
                  <span class="title-md truncate" style="color:inherit;">Liquid Glass DWM Spec</span>
                  <span class="body-sm">Acrylic shader pipeline active at 144 Hz with specular edge highlight.</span>
                </div>
              </div>

              <!-- 4. Notes Window (Opened from Dock) -->
              <div id="preview-window-notes" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-notes" type="button" class="tl tl-r" title="Close Notes" aria-label="Close Notes">×</button>
                    <button id="btn-preview-minimize-notes" type="button" class="tl tl-y" title="Minimize Notes (Magic Lamp)" aria-label="Minimize Notes">−</button>
                    <button id="btn-preview-maximize-notes" type="button" class="tl tl-g" title="Maximize / Restore Notes" aria-label="Maximize or Restore Notes">+</button>
                  </div>
                  <span class="truncate">Notes</span>
                  <span class="mono-sm" style="opacity:0.75;">md</span>
                </div>
                <div class="win-pane">
                  <span class="title-md truncate" style="color:inherit;">Release Checklist</span>
                  <span class="body-sm truncate">• Auto-fit desktop windows</span>
                  <span class="body-sm truncate">• Magic Lamp Dock funnel</span>
                  <span class="body-sm truncate">• Win11 24H2 tray bridge</span>
                </div>
              </div>

              <!-- 5. Interactive System Settings Window (Opened from Dock or Menu Bar) -->
              <div id="preview-window-settings" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-settings" type="button" class="tl tl-r" title="Close System Settings" aria-label="Close System Settings">×</button>
                    <button id="btn-preview-minimize-settings" type="button" class="tl tl-y" title="Minimize System Settings (Magic Lamp)" aria-label="Minimize System Settings">−</button>
                    <button id="btn-preview-maximize-settings" type="button" class="tl tl-g" title="Maximize / Restore System Settings" aria-label="Maximize or Restore System Settings">+</button>
                  </div>
                  <span class="truncate">System Settings</span>
                  <span class="mono-sm" style="opacity:0.75;">Tahoe</span>
                </div>
                <div class="win-pane" style="padding:8px;">
                  <div class="settings-tabs" role="tablist" aria-label="System Settings categories">
                    <button id="settings-tab-wifi" data-settings-tab="wifi" type="button" role="tab" aria-selected="true" class="settings-tab-btn active">Wi-Fi</button>
                    <button id="settings-tab-bluetooth" data-settings-tab="bluetooth" type="button" role="tab" aria-selected="false" class="settings-tab-btn">Bluetooth</button>
                    <button id="settings-tab-sound" data-settings-tab="sound" type="button" role="tab" aria-selected="false" class="settings-tab-btn">Sound</button>
                    <button id="settings-tab-dock" data-settings-tab="dock" type="button" role="tab" aria-selected="false" class="settings-tab-btn">Dock</button>
                  </div>

                  <div id="settings-panel-wifi" class="settings-panel">
                    <div class="settings-row">
                      <div class="dll-meta"><span class="label-sm" style="color:inherit;font-weight:600;">Wi-Fi</span><span id="settings-wifi-status" class="mono-sm text-primary truncate">Studio 6E · 1.2 Gbps</span></div>
                      <button id="settings-toggle-wifi" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
                    </div>
                    <div class="settings-row">
                      <span class="body-sm truncate">Known Network: Studio 6E</span>
                      <span class="mono-sm body-sm">WPA3</span>
                    </div>
                  </div>

                  <div id="settings-panel-bluetooth" class="settings-panel hidden">
                    <div class="settings-row">
                      <div class="dll-meta"><span class="label-sm" style="color:inherit;font-weight:600;">Bluetooth</span><span id="settings-bt-status" class="mono-sm text-primary truncate">Connected · 2 devices</span></div>
                      <button id="settings-toggle-bluetooth" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
                    </div>
                    <div class="settings-row">
                      <span class="body-sm truncate">AirPods Pro 2 · Magic Trackpad</span>
                      <span id="settings-bt-badge" class="mono-sm text-primary">Active</span>
                    </div>
                  </div>

                  <div id="settings-panel-sound" class="settings-panel hidden">
                    <div class="settings-row" style="flex-direction:column;align-items:stretch;">
                      <div class="row-between">
                        <span class="label-sm" style="color:inherit;font-weight:600;">Output Volume</span>
                        <div class="row-gap-xs">
                          <span id="settings-sound-val" class="mono-sm text-primary">72 %</span>
                          <button id="settings-toggle-mute" type="button" class="btn btn-soft btn-xs"><span id="settings-mute-label">Mute</span></button>
                        </div>
                      </div>
                      <input id="settings-slider-volume" type="range" min="0" max="100" value="72">
                    </div>
                    <div class="settings-row">
                      <span class="body-sm truncate">Output: Studio Speakers</span>
                      <span class="mono-sm body-sm">24-bit</span>
                    </div>
                  </div>

                  <div id="settings-panel-dock" class="settings-panel hidden">
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Desktop &amp; Dock</span>
                      <span class="mono-sm text-primary">Auto-hide</span>
                    </div>
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Minimize Effect</span>
                      <span class="mono-sm body-sm">Magic Lamp</span>
                    </div>
                  </div>
                </div>
              </div>

              <!-- 6. GlassForge Daemon Window (Opened from Dock) -->
              <div id="preview-window-glassforge" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:16px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-glassforge" type="button" class="tl tl-r" title="Close GlassForge Daemon" aria-label="Close GlassForge Daemon">×</button>
                    <button id="btn-preview-minimize-glassforge" type="button" class="tl tl-y" title="Minimize GlassForge Daemon (Magic Lamp)" aria-label="Minimize GlassForge Daemon">−</button>
                    <button id="btn-preview-maximize-glassforge" type="button" class="tl tl-g" title="Maximize / Restore GlassForge Daemon" aria-label="Maximize or Restore GlassForge Daemon">+</button>
                  </div>
                  <span class="truncate">GlassForge</span>
                  <span class="text-primary">{SVG_LAYERS}</span>
                </div>
                <div class="win-pane">
                  <span class="mono-sm text-primary truncate">Rust · Native DWM · v2.0.1</span>
                  <span class="body-sm truncate">3/3 x64 Hook DLLs active · 0 bottom strip</span>
                </div>
              </div>

              <!-- Single Mode: Control Center Widget -->
              <div id="preview-control-center" class="hidden preview-cc tahoe-glass-surface" style="border-radius:16px;">
                <div class="row-between">
                  <span class="label-md" style="color:inherit;">Control Center</span>
                  <span class="dll-chip">DWM OK</span>
                </div>
                <div class="cc-tiles-3">
                  <button id="cc-btn-wifi" type="button" class="cc-tile-btn" title="Adjust Wi-Fi in System Settings"><span id="cc-icon-wifi" class="text-primary">{SVG_WIFI}</span><span id="cc-label-wifi" class="truncate">Studio 6E</span></button>
                  <button id="cc-btn-bluetooth" type="button" class="cc-tile-btn" title="Adjust Bluetooth in System Settings"><span id="cc-icon-bluetooth" class="text-primary">{SVG_BT}</span><span id="cc-label-bluetooth" class="truncate">Connected</span></button>
                  <button id="cc-btn-sound" type="button" class="cc-tile-btn" title="Adjust Sound in System Settings"><span id="cc-icon-sound" class="text-primary">{SVG_VOL}</span><span id="cc-label-sound" class="truncate">72 %</span></button>
                </div>
                <div class="cc-meter">
                  <div class="row-between"><span class="label-sm" style="color:inherit;">Display Refraction</span><span id="preview-refraction-val" class="mono-sm">28 px</span></div>
                  <div class="meter-track"><div id="preview-refraction-bar" class="meter-fill" style="width:58%;"></div></div>
                </div>
              </div>
            </div>

            <!-- Simulated Classic macOS Dock (6 interactive apps + Trash) -->
            <div id="preview-dock-wrapper" class="dock-wrap-bottom-float">
              <div id="preview-dock" class="preview-dock tahoe-glass-surface">
                <button id="dock-icon-finder" type="button" class="dock-slot-btn" title="Open / Minimize Tahoe Workspace">
                  <div class="classic-dock-icon d-finder"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg></div>
                  <span id="dock-dot-finder" class="dock-dot"></span>
                </button>
                <button id="dock-icon-safari" type="button" class="dock-slot-btn" title="Open / Minimize Safari">
                  <div class="classic-dock-icon d-safari"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg></div>
                  <span id="dock-dot-safari" class="dock-dot off"></span>
                </button>
                <button id="dock-icon-terminal" type="button" class="dock-slot-btn" title="Open / Minimize Rust Terminal">
                  <div class="classic-dock-icon d-term"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg></div>
                  <span id="dock-dot-terminal" class="dock-dot"></span>
                </button>
                <button id="dock-icon-notes" type="button" class="dock-slot-btn" title="Open / Minimize Notes">
                  <div class="classic-dock-icon d-notes"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="13" y2="17"/></svg></div>
                  <span id="dock-dot-notes" class="dock-dot off"></span>
                </button>
                <button id="dock-icon-settings" type="button" class="dock-slot-btn" title="Open / Minimize System Settings">
                  <div class="classic-dock-icon d-settings"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg></div>
                  <span id="dock-dot-settings" class="dock-dot off"></span>
                </button>
                <div id="preview-dock-separator" class="dock-sep-v"></div>
                <button id="dock-icon-glassforge" type="button" class="dock-slot-btn" title="Open / Minimize GlassForge Daemon">
                  <div id="preview-dock-glassforge-icon" class="classic-dock-icon d-glassforge"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg></div>
                  <span id="dock-dot-glassforge" class="dock-dot off"></span>
                </button>
                <div class="dock-slot-btn" title="Trash">
                  <div class="classic-dock-icon d-trash"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14H6L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/></svg></div>
                  <span class="dock-dot off"></span>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- 3 Material Sliders -->
        <div class="grid-3">
          <label class="slider-card">
            <div class="slider-head"><span class="label-md">Glass Blur Sigma</span><span id="val-blur" class="slider-val">28 px</span></div>
            <input id="slider-blur" type="range" min="4" max="48" value="28" step="1">
          </label>
          <label class="slider-card">
            <div class="slider-head"><span class="label-md">Window Corner Radius</span><span id="val-radius" class="slider-val">16 px</span></div>
            <input id="slider-radius" type="range" min="8" max="24" value="16" step="4">
          </label>
          <label class="slider-card">
            <div class="slider-head"><span class="label-md">Glass Tint Opacity</span><span id="val-opacity" class="slider-val">64 %</span></div>
            <input id="slider-opacity" type="range" min="20" max="85" value="64" step="1">
          </label>
        </div>

        <!-- Dock Customization & Theme Settings Row -->
        <div class="grid-2">
          <!-- Card 1: macOS Dock Customization -->
          <article class="card card-compact">
            <header class="card-header-center">
              <div class="row-gap-sm text-primary">{SVG_DOCK}<h2 class="title-md">macOS Dock Customization</h2></div>
              <a href="#" data-nav="dll-dock" class="mono-sm body-sm" style="text-decoration:none;">tahoe_dock.dll →</a>
            </header>

            <label class="section-stack" style="gap:4px;">
              <div class="slider-head"><span class="label-md">Icon Size</span><span id="val-dock-size" class="slider-val">40 px</span></div>
              <input id="slider-dock-size" type="range" min="32" max="52" value="40" step="2">
            </label>

            <div class="row-between">
              <span class="label-md">Position on Screen</span>
              <div class="seg-group" role="group" aria-label="Dock position">
                <button type="button" data-dock-pos="bottom" class="seg-btn dock-pos-btn active">Bottom</button>
                <button type="button" data-dock-pos="left" class="seg-btn dock-pos-btn">Left</button>
                <button type="button" data-dock-pos="right" class="seg-btn dock-pos-btn">Right</button>
              </div>
            </div>

            <div class="row-between">
              <span class="label-md">Minimize Effect</span>
              <div class="row-gap-xs">
                <div class="seg-group" role="group" aria-label="Minimize effect">
                  <button type="button" data-min-effect="magic-lamp" class="seg-btn min-effect-btn active">Magic Lamp</button>
                  <button type="button" data-min-effect="scale" class="seg-btn min-effect-btn">Scale</button>
                </div>
                <button id="btn-test-minimize" type="button" class="btn btn-soft btn-xs text-primary"><span id="btn-test-minimize-label">Minimize</span></button>
              </div>
            </div>

            <div class="grid-2" style="align-items:center;">
              <label class="section-stack" style="gap:4px;">
                <div class="slider-head"><span class="label-sm">Minimize Duration</span><span id="val-min-duration" class="slider-val">460 ms</span></div>
                <input id="slider-min-duration" type="range" min="240" max="800" value="460" step="20">
              </label>
              <div class="section-stack" style="gap:4px;">
                <span class="label-sm">Curve Easing</span>
                <div class="seg-group seg-group-stretch">
                  <button type="button" data-easing="smoothstep" class="seg-btn easing-btn active">Smooth</button>
                  <button type="button" data-easing="quartic" class="seg-btn easing-btn">Quartic</button>
                  <button type="button" data-easing="snappy" class="seg-btn easing-btn">Snappy</button>
                </div>
              </div>
            </div>

            <div class="grid-2 divider-top">
              <label class="row-between" style="cursor:pointer;">
                <span class="label-sm" style="color:var(--on-surface);">Magnification</span>
                <button id="switch-magnify" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
              <label class="row-between" style="cursor:pointer;">
                <span class="label-sm" style="color:var(--on-surface);">Auto-hide</span>
                <button id="switch-autohide" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
            </div>
          </article>

          <!-- Card 2: Theme & Appearance -->
          <article class="card card-compact">
            <header class="card-header-center">
              <div class="row-gap-sm text-primary">
                <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="13.5" cy="6.5" r="0.5" fill="currentColor"/><circle cx="17.5" cy="10.5" r="0.5" fill="currentColor"/><circle cx="8.5" cy="7.5" r="0.5" fill="currentColor"/><circle cx="6.5" cy="12.5" r="0.5" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/></svg>
                <h2 class="title-md">Theme &amp; Appearance</h2>
              </div>
              <span class="mono-sm body-sm">Win32 DWM Theme</span>
            </header>

            <div class="row-between">
              <span class="label-md">Appearance</span>
              <div class="seg-group" role="group" aria-label="Appearance mode">
                <button type="button" data-theme-mode="light" class="seg-btn theme-mode-btn active">Light</button>
                <button type="button" data-theme-mode="dark" class="seg-btn theme-mode-btn">Dark</button>
                <button type="button" data-theme-mode="auto" class="seg-btn theme-mode-btn">Auto</button>
              </div>
            </div>

            <div class="row-between">
              <span class="label-md">System Accent</span>
              <div class="swatch-row" role="group" aria-label="System accent color">
                <button type="button" data-accent="emerald" title="Tahoe Emerald" class="accent-swatch sw-emerald active"></button>
                <button type="button" data-accent="amber" title="Burnt Amber" class="accent-swatch sw-amber"></button>
                <button type="button" data-accent="berry" title="Sierra Berry" class="accent-swatch sw-berry"></button>
                <button type="button" data-accent="graphite" title="Graphite" class="accent-swatch sw-graphite"></button>
              </div>
            </div>

            <div class="divider-top">
              <label class="row-between" style="cursor:pointer;">
                <span class="label-sm" style="color:var(--on-surface);">Reduce Transparency (Contrast Boost)</span>
                <button id="switch-reduce-transparency" type="button" role="switch" aria-checked="false" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
            </div>

            <div class="service-box" style="margin-top:auto;">
              <div class="dll-meta">
                <span class="label-md">Global Hotkeys Active</span>
                <span class="mono-sm body-sm">Ctrl+Alt+G (Studio) · Ctrl+Alt+Shift+R (Restore)</span>
              </div>
            </div>
          </article>
        </div>
      </section>
    </div>
  </main>
</div>
"##));

    // =========================================================================
    // VIEW 2: dwm_glass.dll DETAIL (glassforge_dwm_glass.dll_detail)
    // =========================================================================
    html.push_str(&format!(r##"
<div id="view-dll-dwm" class="view-page">
  <header class="studio-header">
    <div class="header-inner">
      <div class="brand-group">
        <button type="button" data-nav="workbench" class="btn btn-soft btn-sm">{SVG_BACK}<span>Workbench</span></button>
        <div class="brand-icon">{SVG_MEM}</div>
        <div class="brand-text">
          <div class="brand-title-row">
            <h1 class="brand-title">dwm_glass.dll</h1>
            <span class="env-pill">v2.0.1 · x64</span>
          </div>
          <p class="brand-subtitle">DirectComposition blur pass &amp; Tahoe specular rim compositor hook</p>
        </div>
      </div>
      <div class="header-actions">
        <span id="dwm-status-badge" class="status-badge"><span class="status-dot"></span><span id="dwm-status-text">Injected · 0.8 ms</span></span>
        <button type="button" data-reinject="dwm" class="btn btn-primary">{SVG_BOLT}<span id="dwm-reinject-label">Re-inject DLL</span></button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl col-stack">
      <section class="metrics-grid">
        <article class="card card-compact"><span class="label-sm">Target Host Process</span><span id="dwm-host-pid" class="mono-sm">dwm.exe</span><span class="body-sm">Session 1 · DWM Bridge</span></article>
        <article class="card card-compact"><span class="label-sm">GPU Frame Overhead</span><span id="dwm-metric-overhead" class="headline-md text-primary">0.8 ms</span><span class="body-sm">144 Hz VSync locked</span></article>
        <article class="card card-compact"><span class="label-sm">Working Set Memory</span><span id="dwm-mem" class="headline-md">4.6 MB</span><span class="body-sm">Multi-pass Acrylic/Mica</span></article>
        <article class="card card-compact"><span class="label-sm">Binary Verification</span><span class="title-md text-primary">SHA-256 Verified</span><span id="dwm-sha-hash" class="mono-sm body-sm">SHA-256 OK</span></article>
      </section>

      <div class="detail-grid">
        <div class="col-stack">
          <section class="card">
            <header class="card-header-center">
              <div><h2 class="headline-md">Hooked Win32 &amp; DWM Exports</h2><p class="body-sm">Active DWM attribute overrides and WinEvent hooks</p></div>
              <span id="dwm-active-hooks-count" class="dll-chip">4 / 4 Active</span>
            </header>
            <table class="export-table">
              <thead><tr><th>Export Symbol</th><th>Address</th><th>Latency</th><th class="text-right">Hook</th></tr></thead>
              <tbody>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmEnableBlurBehindWindow</span><span class="body-sm">Acrylic &amp; liquid glass backdrop tier</span></div></td><td class="mono-sm body-sm">0x7FF9A2140180</td><td class="mono-sm text-primary">0.21 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmSetWindowAttribute</span><span class="body-sm">Overrides corner radius &amp; dark mode</span></div></td><td class="mono-sm body-sm">0x7FF9A21448C0</td><td class="mono-sm text-primary">0.14 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">NtDCompositionCreateVisual</span><span class="body-sm">Applies Tahoe specular rim border color</span></div></td><td class="mono-sm body-sm">0x7FF9A2149210</td><td class="mono-sm text-primary">0.32 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">SetWindowCompositionAttribute</span><span class="body-sm">Syncs caption tint &amp; composition alpha</span></div></td><td class="mono-sm body-sm">0x7FF9A214D640</td><td class="mono-sm text-primary">0.13 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="8" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
              </tbody>
            </table>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="headline-md">Module Parameters</h2><span class="mono-sm body-sm">Native IPC Live Sync</span></header>
            <div class="grid-2">
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Kawase Blur Passes</span><span id="val-passes" class="slider-val">4 passes</span></div>
                <input id="slider-passes" type="range" min="1" max="8" value="4" step="1">
              </label>
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Specular Rim Intensity</span><span id="val-rim" class="slider-val">55 %</span></div>
                <input id="slider-rim" type="range" min="0" max="100" value="55" step="5">
              </label>
            </div>
          </section>
        </div>

        <div class="col-stack">
          <section class="card">
            <div><h2 class="headline-md">Module Actions</h2><p class="body-sm">Control hook lifecycle, verify SHA-256, or roll back to native DWM.</p></div>
            <button type="button" data-reinject="dwm" class="btn btn-primary btn-full">{SVG_REFRESH}<span>Reload &amp; Re-inject dwm_glass.dll</span></button>
            <div class="grid-2">
              <button type="button" data-verify="dwm" class="btn btn-secondary btn-sm">{SVG_SHIELD}<span>Verify SHA-256</span></button>
              <button id="btn-trace-dwm" type="button" class="btn btn-secondary btn-sm"><span>Capture Trace</span></button>
            </div>
            <footer class="card-footer">
              <span class="body-sm">Safe unload restores Win11 DWM</span>
              <button type="button" data-eject="dwm" class="btn btn-danger btn-sm">{SVG_EJECT}<span id="dwm-eject-label">Eject DLL</span></button>
            </footer>
          </section>

          <section class="card">
            <h2 class="title-md">Crate &amp; Toolchain Metadata</h2>
            <div class="meta-list">
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">dwm-glass v2.0.1</span></div>
              <div class="meta-row"><span class="label-md body-sm">Toolchain</span><span class="mono-sm">rustc stable (msvc-x64)</span></div>
              <div class="meta-row"><span class="label-md body-sm">Compositor</span><span class="mono-sm">Direct2D + Win11 DWM</span></div>
              <div class="meta-row"><span class="label-md body-sm">Binary Path</span><span id="dwm-bin-path" class="mono-sm body-sm meta-path">dwm_glass.dll</span></div>
            </div>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="title-md">Live IPC Event Stream</h2><span class="mono-sm text-primary">pipe://glassforge</span></header>
            <ul id="dwm-ipc-log" class="ipc-log"></ul>
          </section>
        </div>
      </div>
    </div>
  </main>
</div>
"##));

    // =========================================================================
    // VIEW 3: tahoe_dock.dll DETAIL (glassforge_tahoe_dock.dll_detail)
    // =========================================================================
    html.push_str(&format!(r##"
<div id="view-dll-dock" class="view-page">
  <header class="studio-header">
    <div class="header-inner">
      <div class="brand-group">
        <button type="button" data-nav="workbench" class="btn btn-soft btn-sm">{SVG_BACK}<span>Workbench</span></button>
        <div class="brand-icon">{SVG_DOCK}</div>
        <div class="brand-text">
          <div class="brand-title-row">
            <h1 class="brand-title">tahoe_dock.dll</h1>
            <span class="env-pill">v2.0.1 · x64</span>
          </div>
          <p class="brand-subtitle">Classic Tahoe floating dock, Magic Lamp wave magnification &amp; Win11 taskbar hider</p>
        </div>
      </div>
      <div class="header-actions">
        <span id="dock-status-badge" class="status-badge"><span class="status-dot"></span><span id="dock-status-text">Injected · 0.3 ms</span></span>
        <button type="button" data-reinject="dock" class="btn btn-primary">{SVG_BOLT}<span id="dock-reinject-label">Re-inject DLL</span></button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl col-stack">
      <section class="metrics-grid">
        <article class="card card-compact"><span class="label-sm">Target Host Process</span><span id="dock-host-pid" class="mono-sm">explorer.exe</span><span class="body-sm">Shell_TrayWnd replaced</span></article>
        <article class="card card-compact"><span class="label-sm">Dock Frame Latency</span><span id="dock-metric-overhead" class="headline-md text-primary">0.3 ms</span><span class="body-sm">Direct2D + Acrylic · 144 Hz</span></article>
        <article class="card card-compact"><span class="label-sm">Working Set Memory</span><span id="dock-mem" class="headline-md">3.1 MB</span><span class="body-sm">Native Win32 HICON cache</span></article>
        <article class="card card-compact"><span class="label-sm">Binary Verification</span><span class="title-md text-primary">SHA-256 Verified</span><span id="dock-sha-hash" class="mono-sm body-sm">SHA-256 OK</span></article>
      </section>

      <div class="detail-grid">
        <div class="col-stack">
          <section class="card">
            <header class="card-header-center">
              <div><h2 class="headline-md">Hooked Taskbar &amp; Shell Exports</h2><p class="body-sm">Win32 hooks managing taskbar hiding, work area, and Dock topmost z-order</p></div>
              <span id="dock-active-hooks-count" class="dll-chip">4 / 4 Active</span>
            </header>
            <table class="export-table">
              <thead><tr><th>Export Symbol</th><th>Address</th><th>Latency</th><th class="text-right">Hook</th></tr></thead>
              <tbody>
                <tr><td><div class="dll-meta"><span class="mono-sm">SHAppBarMessage</span><span class="body-sm">Reserves screen edge work-area for Tahoe Dock</span></div></td><td class="mono-sm body-sm">0x7FF9B8021040</td><td class="mono-sm text-primary">0.06 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">SetTaskmanWindow</span><span class="body-sm">Routes minimize/restore actions to Dock tiles</span></div></td><td class="mono-sm body-sm">0x7FF9B80254A0</td><td class="mono-sm text-primary">0.11 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmSetIconicThumbnail</span><span class="body-sm">Extracts live app HICON &amp; Clear Glass glyphs</span></div></td><td class="mono-sm body-sm">0x7FF9B80291F0</td><td class="mono-sm text-primary">0.08 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">NtUserSetWindowPos</span><span class="body-sm">Keeps Dock shelf topmost &amp; Shell_TrayWnd hidden</span></div></td><td class="mono-sm body-sm">0x7FF9B802D820</td><td class="mono-sm text-primary">0.05 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="8" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
              </tbody>
            </table>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="headline-md">Magic Lamp &amp; Wave Parameters</h2><span class="mono-sm body-sm">Native IPC Live Sync</span></header>
            <div class="grid-2">
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Genie Mesh Subdivisions</span><span id="val-mesh" class="slider-val">36 rows</span></div>
                <input id="slider-mesh" type="range" min="16" max="64" value="36" step="4">
              </label>
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Hover Wave Peak Scale</span><span id="val-wave" class="slider-val">1.48×</span></div>
                <input id="slider-wave" type="range" min="110" max="175" value="148" step="2">
              </label>
            </div>
          </section>
        </div>

        <div class="col-stack">
          <section class="card">
            <div><h2 class="headline-md">Module Actions</h2><p class="body-sm">Reload Dock hooks, verify SHA-256, or restore the native Win11 taskbar.</p></div>
            <button type="button" data-reinject="dock" class="btn btn-primary btn-full">{SVG_REFRESH}<span>Reload &amp; Re-inject tahoe_dock.dll</span></button>
            <div class="grid-2">
              <button type="button" data-verify="dock" class="btn btn-secondary btn-sm">{SVG_SHIELD}<span>Verify SHA-256</span></button>
              <button id="btn-trace-dock" type="button" class="btn btn-secondary btn-sm"><span>Test Genie Mesh</span></button>
            </div>
            <footer class="card-footer">
              <span class="body-sm">Restores native Win11 taskbar</span>
              <button type="button" data-eject="dock" class="btn btn-danger btn-sm">{SVG_EJECT}<span id="dock-eject-label">Eject DLL</span></button>
            </footer>
          </section>

          <section class="card">
            <h2 class="title-md">Crate &amp; Toolchain Metadata</h2>
            <div class="meta-list">
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">tahoe-dock v2.0.1</span></div>
              <div class="meta-row"><span class="label-md body-sm">Toolchain</span><span class="mono-sm">rustc stable (msvc-x64)</span></div>
              <div class="meta-row"><span class="label-md body-sm">Renderer</span><span class="mono-sm">Direct2D + DWM Acrylic</span></div>
              <div class="meta-row"><span class="label-md body-sm">Binary Path</span><span id="dock-bin-path" class="mono-sm body-sm meta-path">tahoe_dock.dll</span></div>
            </div>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="title-md">Live IPC Event Stream</h2><span class="mono-sm text-primary">pipe://glassforge</span></header>
            <ul id="dock-ipc-log" class="ipc-log"></ul>
          </section>
        </div>
      </div>
    </div>
  </main>
</div>
"##));

    // =========================================================================
    // VIEW 4: menubar_hook.dll DETAIL (glassforge_menubar_hook.dll_detail)
    // =========================================================================
    html.push_str(&format!(r##"
<div id="view-dll-menubar" class="view-page">
  <header class="studio-header">
    <div class="header-inner">
      <div class="brand-group">
        <button type="button" data-nav="workbench" class="btn btn-soft btn-sm">{SVG_BACK}<span>Workbench</span></button>
        <div class="brand-icon">{SVG_BAR}</div>
        <div class="brand-text">
          <div class="brand-title-row">
            <h1 class="brand-title">menubar_hook.dll</h1>
            <span class="env-pill">v2.0.1 · x64</span>
          </div>
          <p class="brand-subtitle">Transparent Tahoe menu bar, adaptive luminance sampling &amp; Win11 tray bridge</p>
        </div>
      </div>
      <div class="header-actions">
        <span id="menubar-status-badge" class="status-badge"><span class="status-dot"></span><span id="menubar-status-text">Injected · 0.1 ms</span></span>
        <button type="button" data-reinject="menubar" class="btn btn-primary">{SVG_BOLT}<span id="menubar-reinject-label">Re-inject DLL</span></button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl col-stack">
      <section class="metrics-grid">
        <article class="card card-compact"><span class="label-sm">Target Host Process</span><span id="menubar-host-pid" class="mono-sm">explorer.exe</span><span class="body-sm">NotifyIconOverflowWindow bridged</span></article>
        <article class="card card-compact"><span class="label-sm">Menu Bar Latency</span><span id="menubar-metric-overhead" class="headline-md text-primary">0.1 ms</span><span class="body-sm">DirectWrite + Acrylic · 144 Hz</span></article>
        <article class="card card-compact"><span class="label-sm">Working Set Memory</span><span id="menubar-mem" class="headline-md">1.8 MB</span><span class="body-sm">Native tray bridge pool</span></article>
        <article class="card card-compact"><span class="label-sm">Binary Verification</span><span class="title-md text-primary">SHA-256 Verified</span><span id="menubar-sha-hash" class="mono-sm body-sm">SHA-256 OK</span></article>
      </section>

      <div class="detail-grid">
        <div class="col-stack">
          <section class="card">
            <header class="card-header-center">
              <div><h2 class="headline-md">Hooked Menu Bar &amp; Tray Exports</h2><p class="body-sm">Win32 bridges for system tray icons, Tahoe popup menus, and active app titles</p></div>
              <span id="menubar-active-hooks-count" class="dll-chip">4 / 4 Active</span>
            </header>
            <table class="export-table">
              <thead><tr><th>Export Symbol</th><th>Address</th><th>Latency</th><th class="text-right">Hook</th></tr></thead>
              <tbody>
                <tr><td><div class="dll-meta"><span class="mono-sm">Shell_NotifyIconW</span><span class="body-sm">Bridges Win11 system tray icons into Tahoe menu bar</span></div></td><td class="mono-sm body-sm">0x7FF9B8104120</td><td class="mono-sm text-primary">0.03 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">TrackPopupMenuEx</span><span class="body-sm">Renders Tahoe system &amp; Control Center menus</span></div></td><td class="mono-sm body-sm">0x7FF9B81078A0</td><td class="mono-sm text-primary">0.02 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmGetColorizationColor</span><span class="body-sm">Samples active preset &amp; theme luminance for text</span></div></td><td class="mono-sm body-sm">0x7FF9B810A240</td><td class="mono-sm text-primary">0.02 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">SetWinEventHook</span><span class="body-sm">Tracks foreground window title &amp; active app name</span></div></td><td class="mono-sm body-sm">0x7FF9B810D910</td><td class="mono-sm text-primary">0.03 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="8" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
              </tbody>
            </table>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="headline-md">Menu Bar &amp; Tray Parameters</h2><span class="mono-sm body-sm">Native IPC Live Sync</span></header>
            <div class="grid-2">
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Menu Bar Blur Radius</span><span id="val-mb-blur" class="slider-val">28 px</span></div>
                <input id="slider-mb-blur" type="range" min="12" max="48" value="28" step="2">
              </label>
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Tray Icon Spacing</span><span id="val-mb-spacing" class="slider-val">10 px</span></div>
                <input id="slider-mb-spacing" type="range" min="4" max="16" value="10" step="1">
              </label>
            </div>
          </section>
        </div>

        <div class="col-stack">
          <section class="card">
            <div><h2 class="headline-md">Module Actions</h2><p class="body-sm">Reload menu bar hooks, open the tray bridge manager, or restore Win11 menus.</p></div>
            <button type="button" data-reinject="menubar" class="btn btn-primary btn-full">{SVG_REFRESH}<span>Reload &amp; Re-inject menubar_hook.dll</span></button>
            <div class="grid-2">
              <button type="button" data-verify="menubar" class="btn btn-secondary btn-sm">{SVG_SHIELD}<span>Verify SHA-256</span></button>
              <button type="button" data-nav="tray" class="btn btn-secondary btn-sm">{SVG_TUNE}<span>Tray Manager</span></button>
            </div>
            <footer class="card-footer">
              <span class="body-sm">Restores native Win11 tray</span>
              <button type="button" data-eject="menubar" class="btn btn-danger btn-sm">{SVG_EJECT}<span id="menubar-eject-label">Eject DLL</span></button>
            </footer>
          </section>

          <section class="card">
            <h2 class="title-md">Crate &amp; Toolchain Metadata</h2>
            <div class="meta-list">
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">menubar-hook v2.0.1</span></div>
              <div class="meta-row"><span class="label-md body-sm">Toolchain</span><span class="mono-sm">rustc stable (msvc-x64)</span></div>
              <div class="meta-row"><span class="label-md body-sm">Renderer</span><span class="mono-sm">Direct2D + DirectWrite</span></div>
              <div class="meta-row"><span class="label-md body-sm">Binary Path</span><span id="menubar-bin-path" class="mono-sm body-sm meta-path">menubar_hook.dll</span></div>
            </div>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="title-md">Live IPC Event Stream</h2><span class="mono-sm text-primary">pipe://glassforge</span></header>
            <ul id="menubar-ipc-log" class="ipc-log"></ul>
          </section>
        </div>
      </div>
    </div>
  </main>
</div>
"##));

    // =========================================================================
    // VIEW 5: SYSTEM TRAY & QUICK TOGGLES (glassforge_system_tray_quick_toggles)
    // =========================================================================
    html.push_str(&format!(r##"
<div id="view-tray" class="view-page">
  <header class="studio-header">
    <div class="header-inner">
      <div class="brand-group">
        <button type="button" data-nav="workbench" class="btn btn-soft btn-sm">{SVG_BACK}<span>Workbench</span></button>
        <div class="brand-icon">{SVG_TUNE}</div>
        <div class="brand-text">
          <div class="brand-title-row">
            <h1 class="brand-title">System Tray &amp; Quick Toggles</h1>
            <span class="env-pill">menubar_hook.dll · v2.0.1</span>
          </div>
          <p class="brand-subtitle">Bridge Win11 Shell_TrayWnd icons into the Tahoe menu bar and configure Control Center toggles</p>
        </div>
      </div>
      <div class="header-actions">
        <span class="status-badge"><span class="status-dot"></span><span id="tray-bridge-count">4 / 6 Icons Bridged</span></span>
        <button id="btn-sync-tray" type="button" class="btn btn-primary">{SVG_REFRESH}<span id="btn-sync-label">Sync Tray Bridge</span></button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl tray-grid">
      <!-- Left Column: System Tray Manager + Behavior -->
      <div class="col-stack">
        <section class="card">
          <header class="card-header-center">
            <div><h2 class="headline-md">Win11 System Tray Manager</h2><p class="body-sm">Select which Windows notification icons appear in the Tahoe menu bar</p></div>
            <span class="mono-sm body-sm">Shell_TrayWnd</span>
          </header>

          <div class="section-stack">
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge primary">{SVG_LAYERS}</div><div class="dll-meta"><span class="label-md">GlassForge Compositor</span><span class="mono-sm body-sm">GlassForge.exe · Pinned</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip">Always Show</span><button type="button" role="switch" aria-checked="true" data-tray-id="glassforge" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_WIFI}</div><div class="dll-meta"><span class="label-md">Network &amp; Wi-Fi 6E</span><span class="mono-sm body-sm">explorer.exe · TrayNotify</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip">Always Show</span><button type="button" role="switch" aria-checked="true" data-tray-id="wifi" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_VOL}</div><div class="dll-meta"><span class="label-md">Volume &amp; Spatial Audio</span><span class="mono-sm body-sm">SndVolSSO.dll · WASAPI</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip">Always Show</span><button type="button" role="switch" aria-checked="true" data-tray-id="volume" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_SHIELD}</div><div class="dll-meta"><span class="label-md">Windows Security</span><span class="mono-sm body-sm">SecurityHealthSystray.exe</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip">Always Show</span><button type="button" role="switch" aria-checked="true" data-tray-id="shield" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_CLOUD}</div><div class="dll-meta"><span class="label-md">OneDrive Sync</span><span class="mono-sm body-sm">OneDrive.exe · Overflow</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip muted">Overflow</span><button type="button" role="switch" aria-checked="false" data-tray-id="cloud" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_BT}</div><div class="dll-meta"><span class="label-md">Bluetooth Devices</span><span class="mono-sm body-sm">bthprops.cpl · Overflow</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip muted">Overflow</span><button type="button" role="switch" aria-checked="false" data-tray-id="bluetooth" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
          </div>
        </section>

        <section class="card">
          <h2 class="title-md">Menu Bar Tray Behavior</h2>
          <div class="grid-2">
            <label class="toggle-row toggle-row-sm">
              <span class="label-md">Monochrome Icons</span>
              <button id="switch-monochrome" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
            </label>
            <label class="toggle-row toggle-row-sm">
              <span class="label-md">Auto-Collapse Overflow</span>
              <button id="switch-collapse" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
            </label>
          </div>
          <label class="section-stack" style="gap:5px;">
            <div class="slider-head"><span class="label-md">Tray Icon Spacing</span><span id="val-tray-spacing" class="slider-val">10 px</span></div>
            <input id="slider-tray-spacing" type="range" min="4" max="16" value="10" step="2">
          </label>
        </section>
      </div>

      <!-- Right Column: Live Quick Toggle Panel Preview -->
      <div class="col-stack">
        <section class="card card-compact">
          <header class="card-header-center">
            <div class="row-gap-sm text-primary">{SVG_TUNE}<h2 class="headline-md">Quick Toggle Panel Preview</h2></div>
            <span class="mono-sm body-sm">Live Control Center</span>
          </header>

          <div class="desktop-stage stage-tray">
            <img src="/wallpaper.png" alt="Lake Tahoe alpine wallpaper" class="stage-wallpaper">

            <div class="preview-menubar">
              <div class="mb-left">
                <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>
                <span class="mb-app">Finder</span><span>File</span><span>View</span>
              </div>
              <div id="preview-tray-strip" class="mb-right">
                <span data-preview-tray="glassforge">{SVG_LAYERS}</span>
                <span data-preview-tray="wifi">{SVG_WIFI}</span>
                <span data-preview-tray="volume">{SVG_VOL}</span>
                <span data-preview-tray="shield">{SVG_SHIELD}</span>
                <span data-preview-tray="cloud" class="hidden">{SVG_CLOUD}</span>
                <span data-preview-tray="bluetooth" class="hidden">{SVG_BT}</span>
                <span style="width:1px;height:12px;background:rgba(255,255,255,0.3);"></span>
                <span style="color:#79DB8D;">{SVG_TUNE}</span>
                <span id="tray-preview-clock">Fri 1:03 PM</span>
              </div>
            </div>

            <div class="qt-popover-wrap">
              <div id="quick-toggle-panel" class="qt-popover tahoe-glass-surface">
                <div class="row-between">
                  <div class="row-gap-sm text-primary">{SVG_LAYERS}<span class="title-md" style="color:inherit;">GlassForge Quick Controls</span></div>
                  <span id="qt-total-ms" class="dll-chip">1.2 ms</span>
                </div>

                <div class="grid-2" style="gap:8px;">
                  <button id="qt-glass" type="button" aria-pressed="true" class="qt-tile">
                    <span>{SVG_SPARKLE}</span><div><span class="label-md" style="color:inherit;">Liquid Glass</span><span class="qt-sub">Active</span></div>
                  </button>
                  <button id="qt-dock" type="button" aria-pressed="true" class="qt-tile">
                    <span>{SVG_DOCK}</span><div><span class="label-md" style="color:inherit;">Tahoe Dock</span><span class="qt-sub">Classic</span></div>
                  </button>
                  <button id="qt-menubar" type="button" aria-pressed="true" class="qt-tile">
                    <span>{SVG_BAR}</span><div><span class="label-md" style="color:inherit;">Menu Bar</span><span class="qt-sub">Bridged</span></div>
                  </button>
                  <button id="qt-focus" type="button" aria-pressed="false" class="qt-tile">
                    <span>{SVG_SHIELD}</span><div><span class="label-md" style="color:inherit;">Focus Mode</span><span class="qt-sub">Off</span></div>
                  </button>
                </div>

                <div class="qt-sliders">
                  <label class="section-stack" style="gap:3px;">
                    <div class="slider-head"><span class="label-sm" style="color:var(--on-surface);">Backdrop Blur</span><span id="qt-val-blur" class="slider-val">28 px</span></div>
                    <input id="qt-slider-blur" type="range" min="4" max="48" value="28" step="2">
                  </label>
                  <label class="section-stack" style="gap:3px;">
                    <div class="slider-head"><span class="label-sm" style="color:var(--on-surface);">Display Brightness</span><span id="qt-val-bright" class="slider-val">85 %</span></div>
                    <input id="qt-slider-bright" type="range" min="20" max="100" value="85" step="5">
                  </label>
                </div>

                <div class="row-between">
                  <span class="label-sm" style="color:inherit;opacity:0.8;">Glass Preset</span>
                  <div class="seg-group">
                    <button type="button" data-qt-preset="clear" class="seg-btn qt-preset-btn active">Clear</button>
                    <button type="button" data-qt-preset="tinted" class="seg-btn qt-preset-btn">Tinted</button>
                    <button type="button" data-qt-preset="midnight" class="seg-btn qt-preset-btn">Midnight</button>
                  </div>
                </div>

                <div class="row-between divider-top" style="padding-top:8px;">
                  <span class="mono-sm" style="opacity:0.75;">Ctrl+Alt+G</span>
                  <a href="#" data-nav="workbench" class="label-md text-primary" style="text-decoration:none;">Open Full Workbench →</a>
                </div>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  </main>
</div>
"##));

    html.push_str("<script>");
    html.push_str(STUDIO_JS);
    html.push_str("</script></body></html>");
    html
}
