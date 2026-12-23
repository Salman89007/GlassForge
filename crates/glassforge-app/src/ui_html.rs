use crate::ui_css::STUDIO_CSS;
use crate::ui_script::STUDIO_JS;

pub const MACOS_MESH_JPG: &[u8] = include_bytes!("../../../assets/macos_mesh.jpg");
pub const WALLPAPER_PNG: &[u8] = include_bytes!("../../../assets/tahoe_wallpaper.png");
pub const TAHOE_WAVE_JPG: &[u8] = include_bytes!("../../../assets/tahoe_wave.jpg");

const SVG_APPLE: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="currentColor"><path d="M16.95 13.05c-.03-2.4 1.97-3.57 2.06-3.63-1.13-1.64-2.88-1.86-3.5-1.93-1.48-.15-2.91.88-3.67.88-.76 0-1.92-.86-3.17-.83-1.62.02-3.12.95-3.95 2.41-1.71 2.95-.43 7.32 1.21 9.7.81 1.17 1.77 2.48 3.03 2.43 1.22-.05 1.68-.79 3.15-.79 1.46 0 1.88.79 3.16.76 1.31-.02 2.14-1.19 2.94-2.37.93-1.36 1.31-2.69 1.33-2.76-.03-.02-2.56-.99-2.59-3.87zM14.58 5.78c.67-.81 1.12-1.93.99-3.06-.97.04-2.15.65-2.84 1.46-.61.71-1.15 1.85-1 2.95 1.08.08 2.18-.55 2.85-1.35z"/></svg>"##;
const SVG_GRID_LP: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="5" height="5" rx="1.2"/><rect x="10" y="3" width="5" height="5" rx="1.2"/><rect x="17" y="3" width="5" height="5" rx="1.2"/><rect x="3" y="10" width="5" height="5" rx="1.2"/><rect x="10" y="10" width="5" height="5" rx="1.2"/><rect x="17" y="10" width="5" height="5" rx="1.2"/><rect x="3" y="17" width="5" height="5" rx="1.2"/><rect x="10" y="17" width="5" height="5" rx="1.2"/><rect x="17" y="17" width="5" height="5" rx="1.2"/></svg>"##;
const SVG_FINDER_FACE: &str = r##"<svg class="icon-svg" viewBox="0 0 32 32"><defs><linearGradient id="fgB" x1="0" y1="0" x2="0" y2="1"><stop offset="0%" stop-color="#5AC8FA"/><stop offset="100%" stop-color="#007AFF"/></linearGradient></defs><rect width="32" height="32" rx="7" fill="url(#fgB)"/><path d="M17.2 0H32v32H15.6c-.8-7.5.5-11.8 1.9-13.4l-3.4-.6c0-6.2 1.6-12.7 3.1-18z" fill="#F4F7FC"/><rect x="8.6" y="10" width="2.4" height="4.4" rx="1.2" fill="#1D2736"/><rect x="21" y="10" width="2.4" height="4.4" rx="1.2" fill="#1D2736"/><path d="M7.6 21.4c4.2 5.2 12.6 5.2 16.8 0" fill="none" stroke="#1D2736" stroke-width="2.2" stroke-linecap="round"/></svg>"##;

const SVG_LAYERS: &str = r##"<svg class="icon-svg icon-lg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg>"##;
const SVG_BACK: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/></svg>"##;
const SVG_BOLT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/></svg>"##;
const SVG_SPARKLE: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 5.8L20 10.7l-5.8 1.9L12 18.5l-1.9-5.9L4 10.7l6.1-1.9L12 3z"/></svg>"##;
const SVG_TUNE: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="3" y="5" width="18" height="6" rx="3"/><circle cx="16" cy="8" r="2" fill="currentColor"/><rect x="3" y="13" width="18" height="6" rx="3"/><circle cx="8" cy="16" r="2" fill="currentColor"/></svg>"##;
const SVG_SEARCH: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><circle cx="11" cy="11" r="7"/><line x1="20" y1="20" x2="16.2" y2="16.2"/></svg>"##;
const SVG_REFRESH: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="23 4 23 10 17 10"/><path d="M20.49 15a9 9 0 1 1-2.12-9.36L23 10"/></svg>"##;
const SVG_SHIELD: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="m9 12 2 2 4-4"/></svg>"##;
const SVG_EJECT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 5 5 14 19 14 12 5"/><line x1="5" y1="19" x2="19" y2="19"/></svg>"##;
const SVG_WIFI: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><line x1="12" y1="20" x2="12.01" y2="20"/></svg>"##;
const SVG_VOL: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/></svg>"##;
const SVG_CLOUD: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 10h-1.26A8 8 0 1 0 9 20h9a5 5 0 0 0 0-10z"/></svg>"##;
const SVG_BT: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5"/></svg>"##;
const SVG_MOON: &str = r##"<svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>"##;
const SVG_MEM: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="3"/><rect x="9" y="9" width="6" height="6" rx="1"/></svg>"##;
const SVG_DOCK: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="3"/><line x1="6" y1="16" x2="18" y2="16"/></svg>"##;
const SVG_BAR: &str = r##"<svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="4" width="18" height="16" rx="3"/><line x1="3" y1="9" x2="21" y2="9"/></svg>"##;

pub fn build_studio_html() -> String {
    let mut html = String::with_capacity(60 * 1024);
    html.push_str(r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>GlassForge — Windows 11 to macOS Tahoe 26 Liquid Glass</title>
  <style>"##);
    html.push_str(STUDIO_CSS);
    html.push_str(r##"</style>
</head>
<body>
"##);

    // =========================================================================
    // VIEW 1: WORKBENCH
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
            <span id="env-badge" class="env-pill">v3.0.0 · macOS Edition · Rust · Win11</span>
          </div>
          <p class="brand-subtitle">Complete macOS Desktop · Control Center, Notification Widgets, Launchpad, Stacks &amp; Stage Manager</p>
        </div>
      </div>

      <div class="header-actions">
        <span id="master-status-badge" role="status" class="status-badge">
          <span class="status-dot"></span>
          <span id="master-status-text">3/3 DLLs Verified · 1.0 ms</span>
        </span>
        <button id="btn-open-launchpad" type="button" class="btn btn-soft btn-sm" title="Open Full-Screen Launchpad (Ctrl+Alt+L)">
          {SVG_GRID_LP}
          <span>Launchpad</span>
        </button>
        <button id="btn-open-spotlight" type="button" class="btn btn-soft btn-sm" title="Open macOS Spotlight Search (Ctrl+Alt+Space)">
          {SVG_SEARCH}
          <span>Spotlight</span>
        </button>
        <button type="button" data-nav="tray" class="btn btn-soft btn-sm" title="System Tray &amp; Control Center">
          {SVG_TUNE}
          <span>Tray &amp; Controls</span>
        </button>
        <button id="btn-restore" type="button" class="btn btn-secondary" title="Restores native Windows 11 taskbar, wallpaper, and DWM defaults (Ctrl+Alt+Shift+R)">
          <span>Restore Win11</span>
        </button>
        <button id="btn-apply" type="button" class="btn btn-primary">
          {SVG_SPARKLE}
          <span id="btn-apply-label">Apply macOS Glass</span>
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
              <span id="daemon-pid-text" class="mono-sm body-sm">PID 4812 · 14.2 MB · ABI v4</span>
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
              <h2 class="title-md">Native x64 Hook Modules</h2>
              <p class="body-sm">Direct2D, UpdateLayeredWindow &amp; DWM bridge</p>
            </div>
            <span class="arch-badge">ABI v4</span>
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
            <a href="#" data-nav="dll-dwm" class="dll-row dll-link" title="Inspect dwm_glass.dll exports &amp; specular rim">
              <div class="dll-meta">
                <span class="mono-sm">dwm_glass.dll</span>
                <span class="body-sm">Liquid Glass blur, corners &amp; rim</span>
              </div>
              <span id="dll-status-0" class="dll-chip">Verified · 0.6 ms</span>
            </a>
            <a href="#" data-nav="dll-dock" class="dll-row dll-link" title="Inspect tahoe_dock.dll Liquid Glass Dock &amp; Genie">
              <div class="dll-meta">
                <span class="mono-sm">tahoe_dock.dll</span>
                <span class="body-sm">Anti-aliased Tahoe Dock &amp; Magic Lamp</span>
              </div>
              <span id="dll-status-1" class="dll-chip">Verified · 0.3 ms</span>
            </a>
            <a href="#" data-nav="dll-menubar" class="dll-row dll-link" title="Inspect menubar_hook.dll transparent top bar, Control Center &amp; Spotlight">
              <div class="dll-meta">
                <span class="mono-sm">menubar_hook.dll</span>
                <span class="body-sm">Transparent Bar, Control Center &amp; Spotlight</span>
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
          <h2 class="title-md" style="padding:0 4px;">Tahoe 26 Desktop Modules</h2>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Liquid Glass Windows</span><span class="body-sm">Refractive backdrop &amp; luminous specular rim</span></div>
            <button id="switch-windows" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Transparent Menu Bar</span><span class="body-sm">Borderless Tahoe 26 bar, Glass Menus &amp; CC</span></div>
            <button id="switch-menubar" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Tahoe Floating Dock</span><span class="body-sm">Live-widening Liquid Glass pill &amp; bounce</span></div>
            <button id="switch-dock" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
          <label class="toggle-row">
            <div class="dll-meta"><span class="label-lg">Spotlight &amp; App Launcher</span><span class="body-sm">Ctrl+Alt+Space floating glass pill &amp; orbs</span></div>
            <button id="switch-spotlight" type="button" role="switch" aria-checked="true" class="switch-btn"><span class="switch-thumb"></span></button>
          </label>
        </section>
      </aside>

      <!-- Right Column -->
      <section class="col-stack">
        <!-- 3 Profile Presets -->
        <div class="grid-3">
          <div role="button" tabindex="0" data-preset="clear" class="preset-card active">
            <header class="row-between"><h3 class="title-md">Clear Glass</h3><span class="preset-badge">Active</span></header>
            <p class="body-sm">Signature Tahoe 26 crystal layers with crisp bright specular rims.</p>
          </div>
          <div role="button" tabindex="0" data-preset="tinted" class="preset-card">
            <header class="row-between"><h3 class="title-md">Tinted Mist</h3><span class="preset-badge">Select</span></header>
            <p class="body-sm">Soft sapphire-tinted glass for elevated legibility over vivid waves.</p>
          </div>
          <div role="button" tabindex="0" data-preset="midnight" class="preset-card">
            <header class="row-between"><h3 class="title-md">Midnight Glass</h3><span class="preset-badge">Select</span></header>
            <p class="body-sm">Deep smoked obsidian Liquid Glass with luminous edge highlights.</p>
          </div>
        </div>

        <!-- Live Interactive macOS Desktop Preview -->
        <div class="card card-compact">
          <div class="row-between" style="flex-wrap:nowrap;gap:8px;">
            <div class="row-gap-sm text-primary" style="min-width:0;">
              <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" style="flex-shrink:0;"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
              <h2 class="title-md truncate">Live macOS Desktop Preview</h2>
            </div>
            <div class="row-gap-xs" style="flex-shrink:0;white-space:nowrap;">
              <div class="seg-group" role="group" aria-label="Wallpaper">
                <button id="btn-wp-mesh" type="button" class="seg-btn active">macOS Mesh</button>
                <button id="btn-wp-wave" type="button" class="seg-btn">Tahoe Wave</button>
                <button id="btn-wp-alpine" type="button" class="seg-btn">Alpine</button>
              </div>
              <div class="seg-group" role="group" aria-label="Preview window mode">
                <button id="btn-mode-single" type="button" class="seg-btn">Desktop</button>
                <button id="btn-mode-multi" type="button" class="seg-btn active">Windows</button>
              </div>
              <span id="preview-meta" class="mono-sm body-sm">1920×1080 · Clear Glass · 28 px</span>
            </div>
          </div>

          <div id="desktop-stage" class="desktop-stage">
            <img id="stage-wallpaper-img" src="/macos-mesh.jpg" alt="macOS Warm Mesh Gradient Wallpaper" class="stage-wallpaper">

            <!-- Authentic macOS Frosted Menu Bar (`00:36`, `04:50`) -->
            <div id="preview-menubar" class="preview-menubar frosted">
              <div class="mb-left">
                <button id="menubar-btn-apple" type="button" class="mb-icon-btn" title="Apple Menu">{SVG_APPLE}</button>
                <button id="menubar-btn-app" type="button" class="mb-item mb-app">Finder</button>
                <span class="mb-item">File</span>
                <span class="mb-item">Edit</span>
                <span class="mb-item">View</span>
                <span class="mb-item">Go</span>
                <span class="mb-item">Window</span>
                <span class="mb-item">Help</span>
              </div>
              <div class="mb-right">
                <span class="mb-bat-pill" title="Battery 100%"><span>100%</span><span class="mb-bat-shell"><span class="mb-bat-fill"></span></span></span>
                <button id="menubar-btn-wifi" type="button" class="mb-icon-btn" title="Wi-Fi Popover"><span id="menubar-icon-wifi">{SVG_WIFI}</span></button>
                <button id="menubar-btn-spotlight" type="button" class="mb-icon-btn" title="Spotlight Search">{SVG_SEARCH}</button>
                <button id="menubar-btn-control-center" type="button" class="mb-icon-btn" title="macOS Control Center" aria-expanded="false">{SVG_TUNE}</button>
                <button id="menubar-btn-siri" type="button" class="mb-icon-btn" title="Siri / Spotlight"><span class="mb-siri-orb"></span></button>
                <button id="menubar-btn-clock" type="button" class="mb-item" title="Click for Notification Center &amp; Widgets" style="font-weight:600;padding:2px 6px;"><span id="preview-clock">Sat Feb 15  12:45 PM</span></button>
              </div>
            </div>

            <!-- Authentic macOS Apple Menu (`00:48`) -->
            <div id="preview-apple-menu" class="hidden tahoe-float-menu tahoe-glass-surface">
              <button type="button" class="tmenu-row" data-amenu="about"><span>About This Mac</span></button>
              <div class="tmenu-sep"></div>
              <button type="button" class="tmenu-row" data-amenu="settings"><span>System Settings…</span></button>
              <button type="button" class="tmenu-row" data-amenu="launchpad"><span>Launchpad</span><span class="tmenu-sc">⌃⌥L</span></button>
              <button type="button" class="tmenu-row" data-amenu="spotlight"><span>Spotlight Search…</span><span class="tmenu-sc">⌃⌥␣</span></button>
              <div class="tmenu-sep"></div>
              <button type="button" class="tmenu-row" data-amenu="clear"><span>Glass: Clear</span></button>
              <button type="button" class="tmenu-row" data-amenu="tinted"><span>Glass: Tinted Mist</span></button>
              <button type="button" class="tmenu-row" data-amenu="midnight"><span>Glass: Midnight</span></button>
              <div class="tmenu-sep"></div>
              <button type="button" class="tmenu-row" data-amenu="menubar-style"><span>Toggle Transparent Menu Bar</span></button>
            </div>

            <!-- Authentic macOS Sequoia Control Center (`01:06`, `04:50`) -->
            <div id="preview-macos-cc" class="hidden macos-cc-panel" role="dialog" aria-label="macOS Control Center">
              <div class="tahoe-cc-top-grid">
                <div class="mcc-card">
                  <button id="mcc-wifi" type="button" class="mcc-row"><span class="mcc-badge">{SVG_WIFI}</span><div class="dll-meta"><span style="font-size:11px;font-weight:700;">Wi-Fi</span><span id="mcc-wifi-sub" style="font-size:9.5px;opacity:0.72;">Connected</span></div></button>
                  <button id="mcc-bt" type="button" class="mcc-row"><span class="mcc-badge">{SVG_BT}</span><div class="dll-meta"><span style="font-size:11px;font-weight:700;">Bluetooth</span><span style="font-size:9.5px;opacity:0.72;">On</span></div></button>
                  <button id="mcc-airdrop" type="button" class="mcc-row"><span class="mcc-badge">{SVG_SPARKLE}</span><div class="dll-meta"><span style="font-size:11px;font-weight:700;">AirDrop</span><span id="mcc-preset-sub" style="font-size:9.5px;opacity:0.72;">Clear Glass</span></div></button>
                </div>
                <div style="display:flex;flex-direction:column;gap:6px;">
                  <div class="mcc-card" style="padding:6px 8px;">
                    <button id="mcc-focus" type="button" class="mcc-row"><span id="mcc-focus-badge" class="mcc-badge off">{SVG_MOON}</span><div class="dll-meta"><span style="font-size:11px;font-weight:700;">Focus</span><span id="mcc-focus-sub" style="font-size:9.5px;opacity:0.72;">Off</span></div></button>
                  </div>
                  <div class="mcc-sq-grid">
                    <button id="mcc-stage" type="button" class="mcc-sq-btn"><span>◫</span><span>Stage<br>Manager</span></button>
                    <button id="mcc-mirror" type="button" class="mcc-sq-btn"><span>❐</span><span>Screen<br>Mirroring</span></button>
                  </div>
                </div>
              </div>
              <div class="mcc-card">
                <div class="row-between"><span style="font-size:10.5px;font-weight:700;">Display</span><span id="mcc-disp-val" class="mono-sm" style="font-size:10px;opacity:0.72;">88%</span></div>
                <input id="mcc-slider-disp" type="range" min="20" max="100" value="88" class="mcc-pill-slider">
              </div>
              <div class="mcc-card">
                <div class="row-between"><span style="font-size:10.5px;font-weight:700;">Sound</span><span id="mcc-snd-val" class="mono-sm" style="font-size:10px;opacity:0.72;">72%</span></div>
                <input id="mcc-slider-snd" type="range" min="0" max="100" value="72" class="mcc-pill-slider">
              </div>
              <div class="mcc-card" style="flex-direction:row;align-items:center;justify-content:space-between;padding:6px 8px;">
                <div class="row-gap-xs"><span style="width:28px;height:28px;border-radius:7px;background:linear-gradient(135deg,#FF375F,#AF52DE);color:#FFF;display:flex;align-items:center;justify-content:center;font-size:12px;">♫</span><div class="dll-meta"><span style="font-size:11px;font-weight:700;">Now Playing</span><span style="font-size:9.5px;opacity:0.7;">System Audio Ready</span></div></div>
                <div class="row-gap-xs"><span style="font-size:11px;font-weight:700;opacity:0.8;">▶</span><span style="font-size:11px;font-weight:700;opacity:0.8;">▶▶</span></div>
              </div>
            </div>

            <!-- Interactive Notification Center & Widgets Sidebar (`01:40`, `01:44`) -->
            <div id="preview-nc-drawer" class="hidden preview-nc-drawer">
              <div id="preview-nc-notif" class="nc-card">
                <div class="row-between"><span style="font-size:11px;font-weight:700;">GlassForge macOS</span><button id="btn-nc-clear" type="button" style="border:none;background:rgba(0,0,0,0.08);border-radius:999px;padding:1px 7px;font-size:9.5px;font-weight:600;cursor:pointer;">Clear</button></div>
                <p style="font-size:10px;opacity:0.78;margin-top:3px;">Live Control Center, Launchpad &amp; Fan Stacks active.</p>
              </div>
              <div class="nc-card nc-weather">
                <div class="row-between"><span style="font-size:11px;font-weight:700;">Local Weather</span><span style="font-size:10px;opacity:0.86;">Mostly Clear</span></div>
                <div class="row-between" style="margin-top:2px;"><span style="font-size:26px;font-weight:300;line-height:28px;">72°</span><span style="font-size:9.5px;opacity:0.85;">H:75° L:59°</span></div>
              </div>
              <div class="nc-card">
                <span style="font-size:10.5px;font-weight:700;">Batteries &amp; System</span>
                <div class="nc-rings">
                  <div><div class="nc-ring">⚡</div><span style="font-size:9px;font-weight:600;">100%</span></div>
                  <div><div class="nc-ring">♫</div><span style="font-size:9px;font-weight:600;">72%</span></div>
                  <div><div class="nc-ring">☀</div><span style="font-size:9px;font-weight:600;">88%</span></div>
                  <div><div class="nc-ring">◈</div><span style="font-size:9px;font-weight:600;">44%</span></div>
                </div>
              </div>
            </div>

            <!-- Interactive Stage Manager Left Strip (`04:55`, `05:04`) -->
            <div id="preview-stage-strip" class="hidden preview-stage-strip">
              <button type="button" data-sm-app="terminal" class="sm-thumb"><span style="color:#007AFF;">● ● ●</span><span>Terminal</span></button>
              <button type="button" data-sm-app="notes" class="sm-thumb"><span style="color:#FF9F0A;">● ● ●</span><span>Notes</span></button>
              <button type="button" data-sm-app="settings" class="sm-thumb"><span style="color:#636366;">● ● ●</span><span>Settings</span></button>
            </div>

            <!-- Interactive Preview Full-Stage Launchpad (`01:56`, `02:00`) -->
            <div id="preview-launchpad" class="hidden preview-launchpad">
              <input id="preview-lp-search" type="text" class="lp-search" placeholder="🔍 Search">
              <div id="preview-lp-grid" class="lp-grid"></div>
            </div>

            <!-- Interactive Preview Downloads Curved Fan Stack (`02:04`, `02:16`) -->
            <div id="preview-fan-stack" class="hidden preview-fan-stack">
              <div class="fan-row"><span class="fan-pill">Open in Finder ↗</span><span class="fan-thumb" style="background:#007AFF;color:#FFF;">↗</span></div>
              <div class="fan-row"><span class="fan-pill">Mac_Tutorial_Notes.pdf</span><span class="fan-thumb">PDF</span></div>
              <div class="fan-row"><span class="fan-pill">GlassForge-v3.0.zip</span><span class="fan-thumb">ZIP</span></div>
              <div class="fan-row"><span class="fan-pill">Desktop_Wallpaper.jpg</span><span class="fan-thumb">IMG</span></div>
            </div>

            <!-- Liquid Glass Wi-Fi Popover (`t_399.0s.png`) -->
            <div id="preview-wifi-popover" class="hidden tahoe-wifi-popover tahoe-glass-surface">
              <div class="row-between">
                <span class="label-md" style="color:inherit;">Wi-Fi</span>
                <button id="pop-wifi-switch" type="button" role="switch" aria-checked="true" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </div>
              <div class="tmenu-sep" style="margin:2px 0;"></div>
              <span class="label-sm" style="color:inherit;opacity:0.7;">Known Networks</span>
              <div class="row-gap-sm" style="padding:5px 7px;border-radius:10px;background:rgba(var(--accent-rgb),0.16);">
                <span style="width:24px;height:24px;border-radius:999px;background:var(--accent);color:#FFF;display:flex;align-items:center;justify-content:center;">{SVG_WIFI}</span>
                <span id="popover-label-wifi" class="label-md" style="color:inherit;">FTTH 5GHz</span>
              </div>
              <button id="popover-btn-settings" type="button" class="tmenu-row" style="margin-top:2px;"><span>Wi-Fi Settings…</span><span>›</span></button>
            </div>

            <!-- Authentic Tahoe 26 Modular Floating Liquid Glass Control Center (`frame_25_389.3s.png`) -->
            <div id="menubar-cc-popover" class="hidden tahoe-cc-floating" role="dialog" aria-label="macOS Tahoe 26 Control Center">
              <div class="tahoe-cc-top-grid">
                <div class="tahoe-cc-left-col">
                  <button id="cc-pill-wifi" type="button" class="cc-glass-module cc-pill-btn active-tint">
                    <span class="cc-badge-circle">{SVG_WIFI}</span>
                    <div class="dll-meta"><span style="font-size:11.5px;font-weight:700;">Wi-Fi</span><span id="cc-label-wifi" style="font-size:10px;opacity:0.86;">FTTH 5GHz</span></div>
                  </button>
                  <div class="tahoe-cc-orb-pair">
                    <button id="cc-orb-bt" type="button" class="cc-glass-module cc-orb-btn white-active" title="Bluetooth">{SVG_BT}</button>
                    <button id="cc-orb-glass" type="button" class="cc-glass-module cc-orb-btn white-active" title="Liquid Glass Windows">{SVG_SPARKLE}</button>
                  </div>
                </div>
                <div class="cc-glass-module cc-now-card">
                  <div class="row-between">
                    <div class="cc-now-art">{SVG_LAYERS}</div>
                    <span class="mono-sm" style="color:#FFF;opacity:0.8;font-size:10px;">Tahoe</span>
                  </div>
                  <div class="dll-meta">
                    <span id="cc-preset-name" style="font-size:11.5px;font-weight:700;">Clear Glass</span>
                    <span style="font-size:10px;opacity:0.8;">Liquid Refraction</span>
                  </div>
                  <div class="cc-now-controls">
                    <button id="cc-preset-prev" type="button" class="cc-mini-ctrl">◀</button>
                    <button id="cc-preset-next" type="button" class="cc-mini-ctrl">▶</button>
                  </div>
                </div>
              </div>

              <div class="tahoe-cc-top-grid">
                <button id="cc-pill-focus" type="button" class="cc-glass-module cc-pill-btn">
                  <span class="cc-badge-circle">{SVG_MOON}</span>
                  <div class="dll-meta"><span style="font-size:11.5px;font-weight:700;">Focus</span><span id="cc-label-focus" style="font-size:10px;opacity:0.86;">Off</span></div>
                </button>
                <div class="tahoe-cc-orb-pair">
                  <button id="cc-orb-dock" type="button" class="cc-glass-module cc-orb-btn active-tint" title="Toggle Dock">{SVG_DOCK}</button>
                  <button id="cc-orb-mb" type="button" class="cc-glass-module cc-orb-btn active-tint" title="Transparent Menu Bar">{SVG_BAR}</button>
                </div>
              </div>

              <div class="cc-glass-module cc-slider-capsule">
                <div class="row-between"><span style="font-size:11px;font-weight:600;">Display · Blur</span><span id="cc-val-blur" class="mono-sm" style="color:#FFF;">28 px</span></div>
                <input id="cc-slider-blur" type="range" min="4" max="48" value="28" class="tahoe-range">
              </div>

              <div class="cc-glass-module cc-slider-capsule">
                <div class="row-between"><span style="font-size:11px;font-weight:600;">Sound · Opacity</span><span id="cc-val-opacity" class="mono-sm" style="color:#FFF;">58 %</span></div>
                <input id="cc-slider-opacity" type="range" min="20" max="85" value="58" class="tahoe-range">
              </div>

              <div class="cc-bottom-orbs">
                <button id="cc-orb-theme" type="button" class="cc-glass-module cc-orb-btn" title="Light / Dark Mode">◑</button>
                <button id="cc-orb-icons" type="button" class="cc-glass-module cc-orb-btn" title="Cycle Icon Style">❖</button>
                <button id="cc-orb-spot" type="button" class="cc-glass-module cc-orb-btn" title="Open Spotlight">{SVG_SEARCH}</button>
                <button id="cc-orb-settings" type="button" class="cc-glass-module cc-orb-btn" title="System Settings">⚙</button>
              </div>
              <button id="cc-edit-controls" type="button" class="cc-glass-module cc-edit-pill">Edit Controls</button>
            </div>

            <!-- Authentic Tahoe 26 Liquid Glass Spotlight + 4 Orbs + Apps Grid (`t_395.0s` & `frame_02`) -->
            <div id="preview-spotlight" class="hidden tahoe-spotlight-overlay">
              <div class="spot-top-row">
                <div class="spot-search-pill">
                  {SVG_SEARCH}
                  <input id="spot-input" type="text" placeholder="Spotlight Search">
                </div>
                <button type="button" data-spot-tab="apps" class="spot-orb active" title="Applications"><svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7" rx="2"/><rect x="14" y="3" width="7" height="7" rx="2"/><rect x="3" y="14" width="7" height="7" rx="2"/><rect x="14" y="14" width="7" height="7" rx="2"/></svg></button>
                <button type="button" data-spot-tab="files" class="spot-orb" title="Files"><svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg></button>
                <button type="button" data-spot-tab="glass" class="spot-orb" title="Glass Controls"><svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg></button>
                <button type="button" data-spot-tab="system" class="spot-orb" title="System">{SVG_TUNE}</button>
              </div>
              <div id="spot-apps-panel" class="spot-apps-panel">
                <div class="row-between">
                  <span id="spot-panel-title" class="label-sm" style="font-weight:700;color:#14181F;">Applications</span>
                  <span class="mono-sm" style="opacity:0.65;">Enter / Click to Open</span>
                </div>
                <div id="spot-apps-grid" class="spot-apps-grid"></div>
              </div>
            </div>

            <!-- Desktop Liquid Glass Widgets (`frame_01..28`, adapts to Default/Dark/Clear/Tinted!) -->
            <div id="desktop-widgets" class="desktop-widgets">
              <div class="d-widget w-cal">
                <span style="font-size:9px;font-weight:700;color:#FF3B30;letter-spacing:0.4px;">JUNE</span>
                <span style="font-size:26px;font-weight:700;line-height:26px;">12</span>
                <span style="font-size:9.5px;opacity:0.72;">Thursday</span>
              </div>
              <div class="d-widget w-weather">
                <span style="font-size:9.5px;font-weight:600;opacity:0.9;">Lake Tahoe</span>
                <span style="font-size:24px;font-weight:500;line-height:24px;">72°</span>
                <span style="font-size:9px;opacity:0.86;">Clear · Glass</span>
              </div>
            </div>

            <!-- Auto-fit 6-App Tahoe 26 Floating Windows Area -->
            <div id="preview-windows-area" class="stage-windows">
              <!-- 1. Tahoe 26 Finder Window (`frame_01`) -->
              <div id="preview-window" class="tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <div class="tahoe-toolbar-pill"><span>‹ ›</span><strong>Applications</strong></div>
                  <div class="tahoe-toolbar-pill">{SVG_SEARCH}</div>
                </div>
                <div class="win-body">
                  <div class="win-sidebar">
                    <span class="sb-heading">Favorites</span>
                    <div class="sb-item active"><span>✦</span><span>Applications</span></div>
                    <div class="sb-item"><span>▢</span><span>Desktop</span></div>
                    <div class="sb-item"><span>↓</span><span>Downloads</span></div>
                    <div class="sb-item"><span>◈</span><span>Crates</span></div>
                  </div>
                  <div class="win-content">
                    <div class="row-between"><span class="title-md truncate" style="color:inherit;">GlassForge 3.0</span><span class="mono-sm">ABI v4</span></div>
                    <div class="crate-grid">
                      <div class="crate-tile">
                        <span class="text-primary">{SVG_MEM}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">dwm_glass</span><span id="preview-dwm-ms" class="crate-sub">0.2 ms</span></div>
                      </div>
                      <div class="crate-tile">
                        <span class="text-secondary">{SVG_DOCK}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">tahoe_dock</span><span class="crate-sub">60 FPS</span></div>
                      </div>
                      <div class="crate-tile">
                        <span class="text-primary">{SVG_BAR}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">menubar</span><span class="crate-sub">0.1 ms</span></div>
                      </div>
                      <div class="crate-tile">
                        <span class="text-primary">{SVG_SPARKLE}</span>
                        <div style="min-width:0;"><span class="crate-name truncate">tahoe_wave</span><span class="crate-sub">Liquid</span></div>
                      </div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- 2. Safari Window (`frame_03`) -->
              <div id="preview-window-safari" class="tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-safari" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize-safari" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize-safari" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <div class="url-bar truncate" style="flex:1;max-width:190px;">apple.com/macos/tahoe</div>
                  <div class="tahoe-toolbar-pill">+</div>
                </div>
                <div class="win-pane">
                  <span class="title-md truncate" style="color:inherit;">Liquid Glass Design</span>
                  <span class="body-sm">Optical refraction, transparent borderless Menu Bar, modular Control Center &amp; silky Genie warp.</span>
                  <div class="crate-grid" style="margin-top:4px;">
                    <div class="crate-tile">
                      <span class="text-primary">{SVG_TUNE}</span>
                      <div style="min-width:0;"><span class="crate-name truncate">Control Center</span><span class="crate-sub">Modular</span></div>
                    </div>
                    <div class="crate-tile">
                      <span class="text-primary">{SVG_SEARCH}</span>
                      <div style="min-width:0;"><span class="crate-name truncate">Spotlight 26</span><span class="crate-sub">4 Orbs</span></div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- 3. Rust Terminal Window (`t_416.0s`) -->
              <div id="preview-window-terminal" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-terminal" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize-terminal" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize-terminal" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <span class="truncate">glassforge — zsh</span>
                  <span class="mono-sm" style="opacity:0.75;">pwsh</span>
                </div>
                <div class="term-body">
                  <span style="color:#409CFF;">$ cargo build --release</span>
                  <span style="opacity:0.78;">Compiling glassforge v3.0.0 (macOS Desktop)</span>
                  <span>dwm_glass.dll · specular rim active</span>
                  <span>tahoe_dock.dll · Launchpad, Fan Stacks &amp; Stage Manager</span>
                  <span style="color:#30D158;">menubar_hook.dll · Control Center, Widgets &amp; Spotlight</span>
                </div>
              </div>

              <!-- 4. Notes Window -->
              <div id="preview-window-notes" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-notes" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize-notes" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize-notes" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <span class="truncate">Notes</span>
                  <span class="mono-sm" style="opacity:0.75;">Tahoe 26</span>
                </div>
                <div class="win-pane">
                  <span class="title-md truncate" style="color:inherit;">Tahoe 26 Checklist</span>
                  <span class="body-sm truncate">• Transparent borderless Menu Bar</span>
                  <span class="body-sm truncate">• Modular Floating Control Center</span>
                  <span class="body-sm truncate">• 4 Icon Styles &amp; Spotlight Orbs</span>
                </div>
              </div>

              <!-- 5. Interactive System Settings Window (`frame_15`, `frame_17`) -->
              <div id="preview-window-settings" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-settings" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize-settings" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize-settings" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <span class="truncate">System Settings</span>
                  <span class="mono-sm" style="opacity:0.75;">Tahoe 26</span>
                </div>
                <div class="win-pane" style="padding:8px;">
                  <div class="settings-tabs" role="tablist">
                    <button data-settings-tab="appearance" type="button" class="settings-tab-btn active">Appearance</button>
                    <button data-settings-tab="menubar" type="button" class="settings-tab-btn">Menu Bar</button>
                    <button data-settings-tab="dock" type="button" class="settings-tab-btn">Dock</button>
                    <button data-settings-tab="sound" type="button" class="settings-tab-btn">Sound</button>
                  </div>
                  <div id="settings-panel-appearance" class="settings-panel">
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Icon &amp; Widget Style</span>
                      <span id="settings-icon-style-val" class="mono-sm text-primary">Default</span>
                    </div>
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Wallpaper Tinting</span>
                      <span class="mono-sm text-primary">Active</span>
                    </div>
                  </div>
                  <div id="settings-panel-menubar" class="settings-panel hidden">
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Transparent Menu Bar</span>
                      <span id="settings-mb-mode-val" class="mono-sm text-primary">Tahoe Clear</span>
                    </div>
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Spotlight &amp; Control Center</span>
                      <span class="mono-sm text-primary">Enabled</span>
                    </div>
                  </div>
                  <div id="settings-panel-dock" class="settings-panel hidden">
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Magnification Wave</span>
                      <span class="mono-sm text-primary">Dynamic Pill</span>
                    </div>
                    <div class="settings-row">
                      <span class="label-sm" style="color:inherit;font-weight:600;">Minimize Animation</span>
                      <span class="mono-sm body-sm">Genie Effect</span>
                    </div>
                  </div>
                  <div id="settings-panel-sound" class="settings-panel hidden">
                    <div class="settings-row" style="flex-direction:column;align-items:stretch;">
                      <div class="row-between">
                        <span class="label-sm" style="color:inherit;font-weight:600;">Output Volume</span>
                        <span id="settings-sound-val" class="mono-sm text-primary">72 %</span>
                      </div>
                      <input id="settings-slider-volume" type="range" min="0" max="100" value="72">
                    </div>
                  </div>
                </div>
              </div>

              <!-- 6. GlassForge Window -->
              <div id="preview-window-glassforge" class="hidden tahoe-app-window preview-window tahoe-glass-surface" style="border-radius:20px;">
                <div class="win-titlebar">
                  <div class="traffic-lights">
                    <button id="btn-preview-close-glassforge" type="button" class="tl tl-r" title="Close">×</button>
                    <button id="btn-preview-minimize-glassforge" type="button" class="tl tl-y" title="Minimize (Genie)">−</button>
                    <button id="btn-preview-maximize-glassforge" type="button" class="tl tl-g" title="Zoom">+</button>
                  </div>
                  <span class="truncate">GlassForge</span>
                  <span class="text-primary">{SVG_LAYERS}</span>
                </div>
                <div class="win-pane">
                  <span class="mono-sm text-primary truncate">Rust · Native Win32 · v3.0.0</span>
                  <span class="body-sm truncate">3/3 x64 Hook DLLs · Authentic macOS Desktop</span>
                </div>
              </div>
            </div>

            <!-- Authentic macOS Floating Dock (Finder, Launchpad, Apps | Downloads Fan Stack, GlassForge, Trash) -->
            <div id="preview-dock-wrapper" class="dock-wrap-bottom-float">
              <div id="preview-dock" class="preview-dock tahoe-glass-surface">
                <button id="dock-icon-finder" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Finder</span>
                  <div class="classic-dock-icon d-finder" style="padding:0;overflow:hidden;">{SVG_FINDER_FACE}</div>
                  <span id="dock-dot-finder" class="dock-dot"></span>
                </button>
                <button id="dock-icon-launchpad" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Apps</span>
                  <div class="classic-dock-icon d-launchpad" style="flex-direction:column;gap:3px;padding:6px 5px;"><div style="width:100%;height:6px;border-radius:999px;background:rgba(150,156,166,0.85);"></div><div class="lp-mini-3x3" style="grid-template-columns:repeat(3,1fr);grid-template-rows:repeat(2,1fr);width:100%;gap:2.5px;"><span style="background:#FF8A2B"></span><span style="background:#FF3B8B"></span><span style="background:#2CE5B5"></span><span style="background:#C58CFF"></span><span style="background:#5AC8FA"></span><span style="background:#C7CBD1"></span></div></div>
                  <span class="dock-dot off"></span>
                </button>
                <button id="dock-icon-safari" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Safari</span>
                  <div class="classic-dock-icon d-safari"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg></div>
                  <span id="dock-dot-safari" class="dock-dot"></span>
                </button>
                <button id="dock-icon-terminal" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Terminal</span>
                  <div class="classic-dock-icon d-term"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg></div>
                  <span id="dock-dot-terminal" class="dock-dot off"></span>
                </button>
                <button id="dock-icon-notes" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Notes</span>
                  <div class="classic-dock-icon d-notes"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/><line x1="8" y1="13" x2="16" y2="13"/><line x1="8" y1="17" x2="13" y2="17"/></svg></div>
                  <span id="dock-dot-notes" class="dock-dot off"></span>
                </button>
                <button id="dock-icon-settings" type="button" class="dock-slot-btn">
                  <span class="dock-tip">System Settings</span>
                  <div class="classic-dock-icon d-settings"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg></div>
                  <span id="dock-dot-settings" class="dock-dot off"></span>
                </button>
                <div id="preview-dock-separator" class="dock-sep-v"></div>
                <button id="dock-icon-downloads" type="button" class="dock-slot-btn">
                  <span class="dock-tip">Downloads</span>
                  <div class="classic-dock-icon d-downloads"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/><polyline points="9 13 12 16 15 13"/><line x1="12" y1="10" x2="12" y2="16"/></svg></div>
                  <span class="dock-dot off"></span>
                </button>
                <button id="dock-icon-glassforge" type="button" class="dock-slot-btn">
                  <span class="dock-tip">GlassForge</span>
                  <div class="classic-dock-icon d-glassforge"><svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg></div>
                  <span id="dock-dot-glassforge" class="dock-dot off"></span>
                </button>
                <div class="dock-slot-btn">
                  <span class="dock-tip">Trash</span>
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
            <div class="slider-head"><span class="label-md">Window Corner Radius</span><span id="val-radius" class="slider-val">20 px</span></div>
            <input id="slider-radius" type="range" min="8" max="28" value="20" step="2">
          </label>
          <label class="slider-card">
            <div class="slider-head"><span class="label-md">Glass Tint Opacity</span><span id="val-opacity" class="slider-val">58 %</span></div>
            <input id="slider-opacity" type="range" min="20" max="85" value="58" step="1">
          </label>
        </div>

        <!-- Dock Customization & Tahoe 26 Appearance Row -->
        <div class="grid-2">
          <!-- Card 1: Desktop & Dock -->
          <article class="card card-compact">
            <header class="card-header-center">
              <div class="row-gap-sm text-primary">{SVG_DOCK}<h2 class="title-md">Desktop &amp; Dock</h2></div>
              <a href="#" data-nav="dll-dock" class="mono-sm body-sm" style="text-decoration:none;">tahoe_dock.dll →</a>
            </header>

            <label class="section-stack" style="gap:4px;">
              <div class="slider-head"><span class="label-md">Dock Icon Size</span><span id="val-dock-size" class="slider-val">44 px</span></div>
              <input id="slider-dock-size" type="range" min="32" max="56" value="44" step="2">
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
                  <button type="button" data-min-effect="magic-lamp" class="seg-btn min-effect-btn active">Genie Effect</button>
                  <button type="button" data-min-effect="scale" class="seg-btn min-effect-btn">Scale</button>
                </div>
                <button id="btn-test-minimize" type="button" class="btn btn-soft btn-xs text-primary"><span id="btn-test-minimize-label">Test</span></button>
              </div>
            </div>

            <div class="grid-2" style="align-items:center;">
              <label class="section-stack" style="gap:4px;">
                <div class="slider-head"><span class="label-sm">Duration</span><span id="val-min-duration" class="slider-val">440 ms</span></div>
                <input id="slider-min-duration" type="range" min="240" max="800" value="440" step="20">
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
                <span class="label-sm" style="color:var(--on-surface);">Auto-hide Dock</span>
                <button id="switch-autohide" type="button" role="switch" aria-checked="false" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
            </div>

            <div class="row-between">
              <span class="label-sm" style="color:var(--on-surface);">Downloads Stack</span>
              <div class="seg-group" role="group" aria-label="Downloads stack view">
                <button type="button" data-stack-view="0" class="seg-btn stack-view-btn active">Fan</button>
                <button type="button" data-stack-view="1" class="seg-btn stack-view-btn">Grid</button>
                <button type="button" data-stack-view="2" class="seg-btn stack-view-btn">List</button>
              </div>
            </div>

            <div class="grid-2">
              <label class="row-between" style="cursor:pointer;">
                <span class="label-sm" style="color:var(--on-surface);">Stage Manager</span>
                <button id="switch-stage-manager" type="button" role="switch" aria-checked="false" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
              <label class="row-between" style="cursor:pointer;">
                <span class="label-sm" style="color:var(--on-surface);">Apply Wallpaper</span>
                <button id="switch-apply-wallpaper" type="button" role="switch" aria-checked="false" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
              </label>
            </div>
          </article>

          <!-- Card 2: macOS Tahoe 26 Appearance (`frame_15_236.7s.png`) -->
          <article class="card card-compact">
            <header class="card-header-center">
              <div class="row-gap-sm text-primary">
                <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 3v18"/></svg>
                <h2 class="title-md">Tahoe 26 Appearance</h2>
              </div>
              <span class="mono-sm body-sm">Live Sync</span>
            </header>

            <div class="row-between">
              <span class="label-md">Theme</span>
              <div class="seg-group" role="group" aria-label="Appearance mode">
                <button type="button" data-theme-mode="light" class="seg-btn theme-mode-btn active">Light</button>
                <button type="button" data-theme-mode="dark" class="seg-btn theme-mode-btn">Dark</button>
                <button type="button" data-theme-mode="auto" class="seg-btn theme-mode-btn">Auto</button>
              </div>
            </div>

            <div class="row-between">
              <span class="label-md">Theme Color</span>
              <div class="swatch-row" role="group" aria-label="System accent color">
                <button type="button" data-accent="blue" title="Tahoe Blue" class="accent-swatch sw-blue active"></button>
                <button type="button" data-accent="emerald" title="Tahoe Emerald" class="accent-swatch sw-emerald"></button>
                <button type="button" data-accent="purple" title="Sierra Purple" class="accent-swatch sw-purple"></button>
                <button type="button" data-accent="pink" title="Rose Pink" class="accent-swatch sw-pink"></button>
                <button type="button" data-accent="amber" title="Sunset Orange" class="accent-swatch sw-amber"></button>
                <button type="button" data-accent="graphite" title="Graphite" class="accent-swatch sw-graphite"></button>
              </div>
            </div>

            <!-- 4 Tahoe 26 Icon & Widget Styles (`frame_15`, `t_240.0s`, `t_250.0s`) -->
            <div class="section-stack" style="gap:5px;">
              <span class="label-md">Icon &amp; Widget Style</span>
              <div class="icon-style-grid" role="group" aria-label="Icon style">
                <button type="button" data-icon-style="default" class="icon-style-btn active"><span class="is-preview is-default">✦</span><span>Default</span></button>
                <button type="button" data-icon-style="dark" class="icon-style-btn"><span class="is-preview is-dark">✦</span><span>Dark</span></button>
                <button type="button" data-icon-style="clear" class="icon-style-btn"><span class="is-preview is-clear">✦</span><span>Clear</span></button>
                <button type="button" data-icon-style="tinted" class="icon-style-btn"><span class="is-preview is-tinted">✦</span><span>Tinted</span></button>
              </div>
            </div>

            <div class="row-between divider-top">
              <span class="label-sm" style="color:var(--on-surface);">Menu Bar Style</span>
              <div class="seg-group" role="group" aria-label="Menu bar transparency">
                <button type="button" data-mb-trans="false" class="seg-btn mb-trans-btn active">macOS Frosted</button>
                <button type="button" data-mb-trans="true" class="seg-btn mb-trans-btn">Tahoe Clear</button>
              </div>
            </div>

            <div class="row-between">
              <span class="label-sm" style="color:var(--on-surface);">Control Center</span>
              <div class="seg-group" role="group" aria-label="Control center style">
                <button type="button" data-cc-style="0" class="seg-btn cc-style-btn active">macOS Classic</button>
                <button type="button" data-cc-style="1" class="seg-btn cc-style-btn">Tahoe Modular</button>
              </div>
            </div>

            <div class="row-between">
              <span class="label-sm" style="color:var(--on-surface);">Reduce Transparency</span>
              <button id="switch-reduce-transparency" type="button" role="switch" aria-checked="false" class="switch-btn switch-sm"><span class="switch-thumb"></span></button>
            </div>

            <div class="service-box" style="margin-top:auto;">
              <div class="dll-meta">
                <span class="label-sm" style="color:var(--on-surface);font-weight:600;">macOS Global Hotkeys</span>
                <span class="mono-sm body-sm">Ctrl+Alt+Space (Spotlight) · Ctrl+Alt+L (Launchpad) · Ctrl+Alt+↑ (Mission Control) · Ctrl+Alt+S (Stage) · Ctrl+Alt+←/→ (Tile) · Ctrl+Alt+Shift+R (Restore)</span>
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
    // VIEW 2: dwm_glass.dll DETAIL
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
            <span class="env-pill">v3.0.0 · x64</span>
          </div>
          <p class="brand-subtitle">DirectComposition blur pass &amp; Tahoe 26 specular rim compositor hook</p>
        </div>
      </div>
      <div class="header-actions">
        <span id="dwm-status-badge" class="status-badge"><span class="status-dot"></span><span id="dwm-status-text">Injected · 0.6 ms</span></span>
        <button type="button" data-reinject="dwm" class="btn btn-primary">{SVG_BOLT}<span id="dwm-reinject-label">Re-inject DLL</span></button>
      </div>
    </div>
  </header>

  <main class="workbench">
    <div class="container-xl col-stack">
      <section class="metrics-grid">
        <article class="card card-compact"><span class="label-sm">Target Host Process</span><span id="dwm-host-pid" class="mono-sm">dwm.exe</span><span class="body-sm">Session 1 · DWM Bridge</span></article>
        <article class="card card-compact"><span class="label-sm">GPU Frame Overhead</span><span id="dwm-metric-overhead" class="headline-md text-primary">0.6 ms</span><span class="body-sm">144 Hz VSync locked</span></article>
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
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmEnableBlurBehindWindow</span><span class="body-sm">Acrylic &amp; Liquid Glass backdrop tier</span></div></td><td class="mono-sm body-sm">0x7FF9A2140180</td><td class="mono-sm text-primary">0.18 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmSetWindowAttribute</span><span class="body-sm">Overrides corner radius &amp; dark mode</span></div></td><td class="mono-sm body-sm">0x7FF9A21448C0</td><td class="mono-sm text-primary">0.12 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">NtDCompositionCreateVisual</span><span class="body-sm">Applies Tahoe 26 specular rim border</span></div></td><td class="mono-sm body-sm">0x7FF9A2149210</td><td class="mono-sm text-primary">0.20 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">SetWindowCompositionAttribute</span><span class="body-sm">Syncs caption tint &amp; composition alpha</span></div></td><td class="mono-sm body-sm">0x7FF9A214D640</td><td class="mono-sm text-primary">0.10 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dwm" data-bit="8" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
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
                <div class="slider-head"><span class="label-md">Specular Rim Intensity</span><span id="val-rim" class="slider-val">68 %</span></div>
                <input id="slider-rim" type="range" min="0" max="100" value="68" step="2">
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
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">dwm-glass v3.0.0</span></div>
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
    // VIEW 3: tahoe_dock.dll DETAIL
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
            <span class="env-pill">v3.0.0 · x64</span>
          </div>
          <p class="brand-subtitle">Floating Dock, Launchpad, Downloads Fan Stack, Stage Manager, Mission Control &amp; Cmd+Tab</p>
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
        <article class="card card-compact"><span class="label-sm">Dock Frame Latency</span><span id="dock-metric-overhead" class="headline-md text-primary">0.3 ms</span><span class="body-sm">UpdateLayeredWindow + Acrylic</span></article>
        <article class="card card-compact"><span class="label-sm">Working Set Memory</span><span id="dock-mem" class="headline-md">3.1 MB</span><span class="body-sm">4-Style HICON Shader Cache</span></article>
        <article class="card card-compact"><span class="label-sm">Binary Verification</span><span class="title-md text-primary">SHA-256 Verified</span><span id="dock-sha-hash" class="mono-sm body-sm">SHA-256 OK</span></article>
      </section>

      <div class="detail-grid">
        <div class="col-stack">
          <section class="card">
            <header class="card-header-center">
              <div><h2 class="headline-md">Hooked Taskbar &amp; Shell Exports</h2><p class="body-sm">Win32 hooks managing taskbar hiding, work area, and bilinear Genie warp</p></div>
              <span id="dock-active-hooks-count" class="dll-chip">4 / 4 Active</span>
            </header>
            <table class="export-table">
              <thead><tr><th>Export Symbol</th><th>Address</th><th>Latency</th><th class="text-right">Hook</th></tr></thead>
              <tbody>
                <tr><td><div class="dll-meta"><span class="mono-sm">SHAppBarMessage</span><span class="body-sm">Releases Win11 bottom strip cleanly</span></div></td><td class="mono-sm body-sm">0x7FF9B8021040</td><td class="mono-sm text-primary">0.06 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">SetTaskmanWindow</span><span class="body-sm">Intercepts minimize/restore for Genie funnel</span></div></td><td class="mono-sm body-sm">0x7FF9B80254A0</td><td class="mono-sm text-primary">0.11 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmSetIconicThumbnail</span><span class="body-sm">Extracts live app HICON (Default/Dark/Clear/Tinted)</span></div></td><td class="mono-sm body-sm">0x7FF9B80291F0</td><td class="mono-sm text-primary">0.08 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">NtUserSetWindowPos</span><span class="body-sm">Syncs two-layer Acrylic + Layered Glass Dock</span></div></td><td class="mono-sm body-sm">0x7FF9B802D820</td><td class="mono-sm text-primary">0.05 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="dock" data-bit="8" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
              </tbody>
            </table>
          </section>

          <section class="card">
            <header class="card-header-center"><h2 class="headline-md">Magic Lamp &amp; Wave Parameters</h2><span class="mono-sm body-sm">Native IPC Live Sync</span></header>
            <div class="grid-2">
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Genie Mesh Subdivisions</span><span id="val-mesh" class="slider-val">40 rows</span></div>
                <input id="slider-mesh" type="range" min="16" max="64" value="40" step="4">
              </label>
              <label class="slider-card slider-card-low">
                <div class="slider-head"><span class="label-md">Hover Wave Peak Scale</span><span id="val-wave" class="slider-val">1.50×</span></div>
                <input id="slider-wave" type="range" min="110" max="175" value="150" step="2">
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
              <button id="btn-trace-dock" type="button" class="btn btn-secondary btn-sm"><span>Test Genie Effect</span></button>
            </div>
            <footer class="card-footer">
              <span class="body-sm">Restores native Win11 taskbar</span>
              <button type="button" data-eject="dock" class="btn btn-danger btn-sm">{SVG_EJECT}<span id="dock-eject-label">Eject DLL</span></button>
            </footer>
          </section>

          <section class="card">
            <h2 class="title-md">Crate &amp; Toolchain Metadata</h2>
            <div class="meta-list">
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">tahoe-dock v3.0.0</span></div>
              <div class="meta-row"><span class="label-md body-sm">Toolchain</span><span class="mono-sm">rustc stable (msvc-x64)</span></div>
              <div class="meta-row"><span class="label-md body-sm">Renderer</span><span class="mono-sm">Direct2D Layered + Acrylic</span></div>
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
    // VIEW 4: menubar_hook.dll DETAIL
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
            <span class="env-pill">v3.0.0 · x64</span>
          </div>
          <p class="brand-subtitle">macOS Menu Bar, Control Center, Notification Center &amp; Widgets, About This Mac &amp; Spotlight</p>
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
        <article class="card card-compact"><span class="label-sm">Target Host Process</span><span id="menubar-host-pid" class="mono-sm">explorer.exe</span><span class="body-sm">Top AppBar + Tray Bridge</span></article>
        <article class="card card-compact"><span class="label-sm">Menu Bar Latency</span><span id="menubar-metric-overhead" class="headline-md text-primary">0.1 ms</span><span class="body-sm">DirectWrite + Layered Glass</span></article>
        <article class="card card-compact"><span class="label-sm">Working Set Memory</span><span id="menubar-mem" class="headline-md">2.2 MB</span><span class="body-sm">Control Center + Spotlight</span></article>
        <article class="card card-compact"><span class="label-sm">Binary Verification</span><span class="title-md text-primary">SHA-256 Verified</span><span id="menubar-sha-hash" class="mono-sm body-sm">SHA-256 OK</span></article>
      </section>

      <div class="detail-grid">
        <div class="col-stack">
          <section class="card">
            <header class="card-header-center">
              <div><h2 class="headline-md">Hooked Menu Bar &amp; Tray Exports</h2><p class="body-sm">Win32 bridges for system tray icons, Liquid Glass popups, and active app tracking</p></div>
              <span id="menubar-active-hooks-count" class="dll-chip">4 / 4 Active</span>
            </header>
            <table class="export-table">
              <thead><tr><th>Export Symbol</th><th>Address</th><th>Latency</th><th class="text-right">Hook</th></tr></thead>
              <tbody>
                <tr><td><div class="dll-meta"><span class="mono-sm">Shell_NotifyIconW</span><span class="body-sm">Bridges Win11 system tray icons into Tahoe bar</span></div></td><td class="mono-sm body-sm">0x7FF9B8104120</td><td class="mono-sm text-primary">0.03 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="1" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">TrackPopupMenuEx</span><span class="body-sm">Renders custom Liquid Glass menus &amp; Wi-Fi popover</span></div></td><td class="mono-sm body-sm">0x7FF9B81078A0</td><td class="mono-sm text-primary">0.02 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="2" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
                <tr><td><div class="dll-meta"><span class="mono-sm">DwmGetColorizationColor</span><span class="body-sm">Live desktop blur &amp; vibrancy sampling for capsules</span></div></td><td class="mono-sm body-sm">0x7FF9B810A240</td><td class="mono-sm text-primary">0.02 ms</td><td class="text-right"><button type="button" role="switch" aria-checked="true" data-group="menubar" data-bit="4" class="symbol-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></td></tr>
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
              <div class="meta-row"><span class="label-md body-sm">Rust Crate</span><span class="mono-sm">menubar-hook v3.0.0</span></div>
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
    // VIEW 5: SYSTEM TRAY & MODULAR CONTROL CENTER MANAGER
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
            <h1 class="brand-title">Menu Bar &amp; Modular Control Center</h1>
            <span class="env-pill">menubar_hook.dll · v3.0.0</span>
          </div>
          <p class="brand-subtitle">Configure bridged Win11 tray icons and live macOS Tahoe 26 floating glass controls</p>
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
      <!-- Left Column -->
      <div class="col-stack">
        <section class="card">
          <header class="card-header-center">
            <div><h2 class="headline-md">Win11 System Tray Bridge</h2><p class="body-sm">Select which Windows status icons appear in the Tahoe 26 Menu Bar</p></div>
            <span class="mono-sm body-sm">Shell_TrayWnd</span>
          </header>

          <div class="section-stack">
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge primary">{SVG_LAYERS}</div><div class="dll-meta"><span class="label-md">GlassForge Compositor</span><span class="mono-sm body-sm">GlassForge.exe · Pinned</span></div></div>
              <div class="row-gap-sm"><span class="tray-state-chip dll-chip">Always Show</span><button type="button" role="switch" aria-checked="true" data-tray-id="glassforge" class="tray-switch switch-btn switch-sm"><span class="switch-thumb"></span></button></div>
            </div>
            <div class="dll-row">
              <div class="row-gap-sm"><div class="tray-icon-badge">{SVG_WIFI}</div><div class="dll-meta"><span class="label-md">Network &amp; Wi-Fi 6E</span><span class="mono-sm body-sm">Liquid Glass Wi-Fi Popover</span></div></div>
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
          <h2 class="title-md">Menu Bar Behavior</h2>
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

      <!-- Right Column: Live Modular Tahoe 26 Control Center Preview (`frame_25_389.3s.png`) -->
      <div class="col-stack">
        <section class="card card-compact">
          <header class="card-header-center">
            <div class="row-gap-sm text-primary">{SVG_TUNE}<h2 class="headline-md">Tahoe 26 Modular Control Center</h2></div>
            <span id="qt-total-ms" class="dll-chip">1.0 ms</span>
          </header>

          <div class="desktop-stage stage-tray">
            <img id="tray-wallpaper-img" src="/macos-mesh.jpg" alt="macOS Warm Mesh" class="stage-wallpaper">

            <div class="preview-menubar frosted">
              <div class="mb-left">
                <span class="mb-icon-btn">{SVG_APPLE}</span>
                <span class="mb-item mb-app">Finder</span><span class="mb-item">File</span><span class="mb-item">View</span>
              </div>
              <div id="preview-tray-strip" class="mb-right">
                <span data-preview-tray="glassforge" class="mb-icon-btn">{SVG_LAYERS}</span>
                <span data-preview-tray="shield" class="mb-icon-btn">{SVG_SHIELD}</span>
                <span data-preview-tray="cloud" class="mb-icon-btn hidden">{SVG_CLOUD}</span>
                <span data-preview-tray="volume" class="mb-icon-btn">{SVG_VOL}</span>
                <span data-preview-tray="bluetooth" class="mb-icon-btn hidden">{SVG_BT}</span>
                <span data-preview-tray="wifi" class="mb-icon-btn">{SVG_WIFI}</span>
                <span class="mb-icon-btn">{SVG_SEARCH}</span>
                <span class="mb-icon-btn open">{SVG_TUNE}</span>
                <span id="tray-preview-clock" class="mb-item" style="font-weight:600;">Thu Jun 12  3:03 PM</span>
              </div>
            </div>

            <div class="qt-popover-wrap">
              <div class="tahoe-cc-floating" style="position:relative;top:0;right:0;width:296px;">
                <div class="tahoe-cc-top-grid">
                  <div class="tahoe-cc-left-col">
                    <button id="qt-glass" type="button" aria-pressed="true" class="cc-glass-module cc-pill-btn active-tint">
                      <span class="cc-badge-circle">{SVG_SPARKLE}</span>
                      <div class="dll-meta"><span style="font-size:12px;font-weight:700;">Liquid Glass</span><span class="qt-sub" style="font-size:10px;opacity:0.86;">Active</span></div>
                    </button>
                    <div class="tahoe-cc-orb-pair">
                      <button id="qt-dock" type="button" aria-pressed="true" class="cc-glass-module cc-orb-btn white-active" title="Tahoe Dock">{SVG_DOCK}</button>
                      <button id="qt-menubar" type="button" aria-pressed="true" class="cc-glass-module cc-orb-btn white-active" title="Menu Bar">{SVG_BAR}</button>
                    </div>
                  </div>
                  <div class="cc-glass-module cc-now-card">
                    <div class="row-between">
                      <div class="cc-now-art">{SVG_LAYERS}</div>
                      <span class="mono-sm" style="color:#FFF;opacity:0.85;font-size:10px;">Tahoe 26</span>
                    </div>
                    <div class="dll-meta">
                      <span id="qt-preset-name" style="font-size:12px;font-weight:700;">Clear Glass</span>
                      <span style="font-size:10px;opacity:0.82;">Click preset below</span>
                    </div>
                    <div class="cc-now-controls">
                      <button type="button" data-qt-preset="clear" class="cc-mini-ctrl qt-preset-btn">Clear</button>
                      <button type="button" data-qt-preset="tinted" class="cc-mini-ctrl qt-preset-btn">Mist</button>
                      <button type="button" data-qt-preset="midnight" class="cc-mini-ctrl qt-preset-btn">Dark</button>
                    </div>
                  </div>
                </div>

                <div class="tahoe-cc-top-grid">
                  <button id="qt-focus" type="button" aria-pressed="false" class="cc-glass-module cc-pill-btn">
                    <span class="cc-badge-circle">{SVG_MOON}</span>
                    <div class="dll-meta"><span style="font-size:12px;font-weight:700;">Focus</span><span class="qt-sub" style="font-size:10px;opacity:0.86;">Off</span></div>
                  </button>
                  <div class="tahoe-cc-orb-pair">
                    <span class="cc-glass-module cc-orb-btn" title="Wi-Fi 6E">{SVG_WIFI}</span>
                    <span class="cc-glass-module cc-orb-btn" title="Bluetooth">{SVG_BT}</span>
                  </div>
                </div>

                <div class="cc-glass-module cc-slider-capsule">
                  <div class="row-between"><span style="font-size:11.5px;font-weight:600;">Backdrop Blur</span><span id="qt-val-blur" class="mono-sm" style="color:#FFF;">28 px</span></div>
                  <input id="qt-slider-blur" type="range" min="4" max="48" value="28" step="2" class="tahoe-range">
                </div>

                <div class="cc-glass-module cc-slider-capsule">
                  <div class="row-between"><span style="font-size:11.5px;font-weight:600;">Display Brightness</span><span id="qt-val-bright" class="mono-sm" style="color:#FFF;">88 %</span></div>
                  <input id="qt-slider-bright" type="range" min="20" max="100" value="88" step="2" class="tahoe-range">
                </div>

                <a href="#" data-nav="workbench" class="cc-glass-module cc-edit-pill" style="text-decoration:none;text-align:center;">Edit Controls in Workbench</a>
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
