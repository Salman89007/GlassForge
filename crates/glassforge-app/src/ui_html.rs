pub const WALLPAPER_PNG: &[u8] = include_bytes!("../../../assets/tahoe_wallpaper.png");

pub fn build_studio_html() -> String {
    r##"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>GlassForge — Windows 11 to macOS Tahoe Liquid Glass</title>
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link href="https://fonts.googleapis.com/css2?family=Manrope:wght@600;700&family=Instrument+Sans:wght@400;500;600&family=Fira+Code:wght@500&display=swap" rel="stylesheet">
  <style>
    :root {
      --primary: #00652C;
      --on-primary: #FFFFFF;
      --primary-container: #15803D;
      --secondary: #AC3400;
      --secondary-container: #FD6B36;
      --error: #BA1A1A;
      --surface: #F8F9FA;
      --surface-bright: #FFFFFF;
      --surface-lowest: #FFFFFF;
      --surface-low: #F3F4F5;
      --surface-container: #EDEEEF;
      --surface-high: #E7E8E9;
      --surface-highest: #E1E3E4;
      --on-surface: #191C1D;
      --surface-variant: #DAE6D7;
      --on-surface-variant: #3F493F;
      --outline-variant: #BECABC;
      --dark-on-surface: #E1E3E4;
      --font-display: "Manrope", "Segoe UI Variable Display", "Segoe UI", sans-serif;
      --font-body: "Instrument Sans", "Segoe UI Variable Text", "Segoe UI", sans-serif;
      --font-mono: "Fira Code", "Cascadia Code", "Consolas", monospace;
    }

    *, *::before, *::after { box-sizing: border-box; margin: 0; padding: 0; }

    html, body {
      min-height: 100%;
      background: var(--surface);
      color: var(--on-surface);
      font-family: var(--font-body);
      -webkit-font-smoothing: antialiased;
      user-select: none;
    }

    .app-shell {
      min-height: 100vh;
      display: flex;
      flex-direction: column;
      background: var(--surface);
    }

    /* Top Studio Header */
    .studio-header {
      background: var(--surface-lowest);
      border-bottom: 1px solid var(--outline-variant);
      padding: 10px 24px;
    }

    .header-inner {
      max-width: 1280px;
      margin: 0 auto;
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
    }

    .brand-group {
      display: flex;
      align-items: center;
      gap: 16px;
    }

    .brand-icon {
      width: 40px;
      height: 40px;
      border-radius: 10px;
      background: var(--primary);
      color: var(--on-primary);
      display: flex;
      align-items: center;
      justify-content: center;
      flex-shrink: 0;
    }

    .brand-text {
      display: flex;
      flex-direction: column;
      gap: 4px;
    }

    .brand-title-row {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px;
    }

    .brand-title {
      font-family: var(--font-display);
      font-size: 18px;
      line-height: 24px;
      letter-spacing: -0.1px;
      font-weight: 600;
      color: var(--on-surface);
    }

    .env-pill {
      padding: 3px 10px;
      border-radius: 9999px;
      background: var(--surface-low);
      border: 1px solid var(--outline-variant);
      font-family: var(--font-mono);
      font-size: 12px;
      line-height: 16px;
      font-weight: 500;
      color: var(--on-surface-variant);
      font-variant-numeric: tabular-nums;
    }

    .brand-subtitle {
      font-size: 13px;
      line-height: 18px;
      color: var(--on-surface-variant);
    }

    .header-actions {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 8px;
    }

    .status-badge {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      padding: 5px 10px;
      border-radius: 9999px;
      background: var(--surface-variant);
      color: var(--primary);
      font-size: 12px;
      line-height: 14px;
      letter-spacing: 0.2px;
      font-weight: 500;
      font-variant-numeric: tabular-nums;
    }

    .status-badge.warn {
      background: #FFDAD6;
      color: #93000A;
    }

    .status-dot {
      width: 8px;
      height: 8px;
      border-radius: 9999px;
      background: currentColor;
    }

    .btn {
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 8px;
      padding: 8px 16px;
      border-radius: 10px;
      font-family: var(--font-body);
      font-size: 14px;
      line-height: 18px;
      font-weight: 600;
      cursor: pointer;
      transition: background-color 120ms ease-out, border-color 120ms ease-out, transform 120ms ease-out;
    }

    .btn:active { transform: scale(0.98); }

    .btn-secondary {
      background: var(--surface-lowest);
      color: var(--on-surface);
      border: 1px solid var(--outline-variant);
    }

    .btn-secondary:hover {
      background: var(--surface-low);
    }

    .btn-primary {
      background: var(--primary);
      color: var(--on-primary);
      border: 1px solid transparent;
    }

    .btn-primary:hover {
      background: var(--primary-container);
    }

    .btn-sm {
      padding: 7px 14px;
      font-size: 12px;
      line-height: 16px;
      gap: 5px;
    }

    /* Main 2-Column Workbench */
    .workbench {
      flex: 1;
      padding: 20px 24px 24px;
    }

    .workbench-grid {
      max-width: 1280px;
      margin: 0 auto;
      display: grid;
      grid-template-columns: 356px 1fr;
      gap: 24px;
      align-items: start;
    }

    @media (max-width: 980px) {
      .workbench-grid {
        grid-template-columns: 1fr;
      }
    }

    .col-stack {
      display: flex;
      flex-direction: column;
      gap: 20px;
    }

    .section-stack {
      display: flex;
      flex-direction: column;
      gap: 8px;
    }

    .card {
      background: var(--surface-lowest);
      border: 1px solid var(--outline-variant);
      border-radius: 16px;
      padding: 20px;
      box-shadow: 0 1px 2px rgba(25, 28, 29, 0.05);
      display: flex;
      flex-direction: column;
      gap: 14px;
    }

    .card-compact {
      padding: 16px;
    }

    .card-header {
      display: flex;
      align-items: flex-start;
      justify-content: space-between;
      gap: 8px;
    }

    .title-md {
      font-family: var(--font-display);
      font-size: 15px;
      line-height: 20px;
      font-weight: 600;
      color: var(--on-surface);
    }

    .body-sm {
      font-size: 13px;
      line-height: 18px;
      color: var(--on-surface-variant);
    }

    .mono-sm {
      font-family: var(--font-mono);
      font-size: 12px;
      line-height: 16px;
      font-weight: 500;
      font-variant-numeric: tabular-nums;
    }

    .arch-badge {
      padding: 3px 9px;
      border-radius: 9999px;
      background: var(--surface-low);
      font-family: var(--font-mono);
      font-size: 12px;
      color: var(--on-surface-variant);
    }

    .dll-list {
      display: flex;
      flex-direction: column;
      gap: 8px;
    }

    .dll-row {
      padding: 9px 11px;
      border-radius: 10px;
      background: var(--surface-low);
      border: 1px solid var(--outline-variant);
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }

    .dll-meta {
      display: flex;
      flex-direction: column;
      gap: 2px;
    }

    .dll-chip {
      padding: 3px 9px;
      border-radius: 9999px;
      background: var(--surface-variant);
      color: var(--primary);
      font-size: 12px;
      font-weight: 600;
      font-variant-numeric: tabular-nums;
      white-space: nowrap;
    }

    .dll-chip.missing {
      background: #FFDAD6;
      color: #93000A;
    }

    .card-footer {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
      padding-top: 10px;
      border-top: 1px solid var(--surface-high);
    }

    /* Desktop Module Toggles */
    .toggle-row {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 16px;
      padding: 13px 16px;
      border-radius: 10px;
      background: var(--surface-lowest);
      border: 1px solid var(--outline-variant);
      cursor: pointer;
      transition: border-color 120ms ease-out;
    }

    .toggle-row:hover {
      border-color: var(--primary);
    }

    .toggle-text {
      display: flex;
      flex-direction: column;
      gap: 3px;
    }

    .label-lg {
      font-size: 14px;
      line-height: 18px;
      font-weight: 600;
      color: var(--on-surface);
    }

    .switch-btn {
      position: relative;
      display: inline-flex;
      height: 24px;
      width: 44px;
      flex-shrink: 0;
      cursor: pointer;
      border-radius: 9999px;
      border: 2px solid transparent;
      background: var(--surface-highest);
      transition: background-color 120ms ease-out;
    }

    .switch-btn[aria-checked="true"] {
      background: var(--primary);
    }

    .switch-thumb {
      pointer-events: none;
      display: inline-block;
      height: 20px;
      width: 20px;
      border-radius: 9999px;
      background: var(--surface-bright);
      box-shadow: 0 1px 2px rgba(0, 0, 0, 0.2);
      transform: translateX(0px);
      transition: transform 120ms ease-out;
    }

    .switch-btn[aria-checked="true"] .switch-thumb {
      transform: translateX(20px);
      background: var(--on-primary);
    }

    /* Profile Presets Row */
    .presets-grid {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 14px;
    }

    .preset-card {
      background: var(--surface-low);
      border: 1px solid var(--outline-variant);
      border-radius: 16px;
      padding: 14px 16px;
      cursor: pointer;
      display: flex;
      flex-direction: column;
      gap: 6px;
      transition: background-color 120ms ease-out, border-color 120ms ease-out;
    }

    .preset-card:hover {
      background: var(--surface-lowest);
      border-color: var(--primary);
    }

    .preset-card.active {
      background: var(--surface-lowest);
      border: 2px solid var(--primary);
      padding: 13px 15px;
    }

    .preset-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }

    .preset-badge {
      font-size: 12px;
      font-weight: 600;
      color: var(--on-surface-variant);
    }

    .preset-card.active .preset-badge {
      color: var(--primary);
    }

    /* Live Interactive Desktop Preview Stage */
    .preview-header {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }

    .preview-title-wrap {
      display: flex;
      align-items: center;
      gap: 8px;
      color: var(--primary);
    }

    .desktop-stage {
      position: relative;
      width: 100%;
      min-height: 410px;
      border-radius: 16px;
      overflow: hidden;
      border: 1px solid var(--outline-variant);
      display: flex;
      flex-direction: column;
      justify-content: space-between;
    }

    .stage-wallpaper {
      position: absolute;
      inset: 0;
      width: 100%;
      height: 100%;
      object-fit: cover;
      pointer-events: none;
    }

    .preview-menubar {
      position: relative;
      z-index: 10;
      padding: 6px 14px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      color: var(--dark-on-surface);
      background: rgba(17, 20, 21, 0.68);
      backdrop-filter: blur(20px);
      -webkit-backdrop-filter: blur(20px);
      transition: opacity 240ms cubic-bezier(0.2, 0, 0, 1);
    }

    .mb-left, .mb-right {
      display: flex;
      align-items: center;
      gap: 14px;
      font-size: 12.5px;
    }

    .mb-right { gap: 10px; font-variant-numeric: tabular-nums; }
    .mb-app { font-weight: 600; }

    .stage-windows {
      position: relative;
      z-index: 10;
      flex: 1;
      padding: 20px;
      display: grid;
      grid-template-columns: 1.4fr 0.9fr;
      gap: 16px;
      align-items: center;
    }

    .tahoe-glass-surface {
      box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.55), 0 16px 40px -12px rgba(17, 20, 21, 0.28);
      border: 1px solid rgba(255, 255, 255, 0.42);
      color: var(--on-surface);
    }

    .tahoe-glass-dark {
      box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.22), 0 18px 42px -12px rgba(0, 0, 0, 0.55);
      border: 1px solid rgba(255, 255, 255, 0.18);
      color: var(--dark-on-surface);
    }

    .preview-window {
      overflow: hidden;
      display: flex;
      flex-direction: column;
      transition: all 220ms cubic-bezier(0.2, 0, 0, 1);
    }

    .win-titlebar {
      padding: 8px 14px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      border-bottom: 1px solid rgba(128, 138, 132, 0.24);
      font-size: 12px;
      font-weight: 600;
    }

    .traffic-lights {
      display: flex;
      align-items: center;
      gap: 5px;
    }

    .tl { width: 11px; height: 11px; border-radius: 9999px; }
    .tl-r { background: #BA1A1A; }
    .tl-y { background: #FD6B36; }
    .tl-g { background: #15803D; }

    .win-body {
      display: grid;
      grid-template-columns: 124px 1fr;
      min-height: 185px;
    }

    .win-sidebar {
      padding: 10px 8px;
      border-right: 1px solid rgba(128, 138, 132, 0.22);
      background: rgba(255, 255, 255, 0.28);
      display: flex;
      flex-direction: column;
      gap: 5px;
    }

    .tahoe-glass-dark .win-sidebar {
      background: rgba(255, 255, 255, 0.06);
    }

    .sb-heading {
      font-size: 11px;
      font-weight: 600;
      opacity: 0.72;
      padding: 0 6px 2px;
    }

    .sb-item {
      padding: 5px 6px;
      border-radius: 6px;
      display: flex;
      align-items: center;
      gap: 6px;
      font-size: 12px;
    }

    .sb-item.active {
      background: rgba(255, 255, 255, 0.65);
      font-weight: 600;
    }

    .tahoe-glass-dark .sb-item.active {
      background: rgba(255, 255, 255, 0.14);
    }

    .win-content {
      padding: 14px;
      display: flex;
      flex-direction: column;
      gap: 10px;
    }

    .win-content-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
    }

    .crate-grid {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 8px;
    }

    .crate-tile {
      padding: 9px;
      border-radius: 10px;
      background: rgba(255, 255, 255, 0.62);
      border: 1px solid rgba(255, 255, 255, 0.36);
      display: flex;
      align-items: center;
      gap: 8px;
    }

    .tahoe-glass-dark .crate-tile {
      background: rgba(255, 255, 255, 0.09);
      border-color: rgba(255, 255, 255, 0.14);
    }

    .crate-meta {
      display: flex;
      flex-direction: column;
    }

    .crate-name { font-size: 12px; font-weight: 600; }
    .crate-sub { font-family: var(--font-mono); font-size: 11px; opacity: 0.78; }

    /* Control Center Preview Card */
    .preview-cc {
      padding: 14px;
      display: flex;
      flex-direction: column;
      gap: 10px;
      transition: all 220ms cubic-bezier(0.2, 0, 0, 1);
    }

    .cc-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      font-size: 12.5px;
      font-weight: 600;
    }

    .cc-ok {
      padding: 2px 8px;
      border-radius: 9999px;
      background: var(--surface-variant);
      color: var(--primary);
      font-family: var(--font-mono);
      font-size: 11px;
      font-weight: 600;
    }

    .cc-tiles {
      display: grid;
      grid-template-columns: 1fr 1fr;
      gap: 6px;
    }

    .cc-tile {
      padding: 8px;
      border-radius: 10px;
      background: rgba(255, 255, 255, 0.68);
      display: flex;
      align-items: center;
      gap: 6px;
      font-size: 12px;
      font-weight: 600;
    }

    .tahoe-glass-dark .cc-tile, .tahoe-glass-dark .cc-meter {
      background: rgba(255, 255, 255, 0.10);
    }

    .cc-meter {
      padding: 9px;
      border-radius: 10px;
      background: rgba(255, 255, 255, 0.68);
      display: flex;
      flex-direction: column;
      gap: 6px;
    }

    .cc-meter-head {
      display: flex;
      justify-content: space-between;
      font-size: 11.5px;
      font-weight: 600;
    }

    .meter-track {
      height: 7px;
      width: 100%;
      border-radius: 9999px;
      background: rgba(120, 130, 125, 0.28);
      overflow: hidden;
    }

    .meter-fill {
      height: 100%;
      border-radius: 9999px;
      background: var(--primary);
      transition: width 120ms ease-out;
    }

    /* Preview Floating Dock */
    .stage-dock-wrap {
      position: relative;
      z-index: 10;
      padding-bottom: 14px;
      display: flex;
      justify-content: center;
    }

    .preview-dock {
      padding: 8px 14px;
      border-radius: 20px;
      display: flex;
      align-items: center;
      gap: 8px;
      transition: all 220ms cubic-bezier(0.2, 0, 0, 1);
    }

    .dock-icon {
      width: 38px;
      height: 38px;
      border-radius: 10px;
      background: rgba(255, 255, 255, 0.42);
      border: 1px solid rgba(255, 255, 255, 0.48);
      display: flex;
      align-items: center;
      justify-content: center;
      color: var(--on-surface);
      transition: transform 120ms ease-out, background-color 120ms ease-out;
    }

    .dock-icon:hover { transform: translateY(-4px) scale(1.08); }

    .dock-icon.studio {
      background: rgba(0, 101, 44, 0.88);
      color: #FFFFFF;
    }

    .dock-sep {
      width: 1px;
      height: 26px;
      background: rgba(255, 255, 255, 0.35);
    }

    /* Material Sliders Row */
    .sliders-grid {
      display: grid;
      grid-template-columns: repeat(3, 1fr);
      gap: 14px;
    }

    .slider-card {
      display: flex;
      flex-direction: column;
      gap: 8px;
      padding: 14px 16px;
      border-radius: 10px;
      background: var(--surface-lowest);
      border: 1px solid var(--outline-variant);
    }

    .slider-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
      font-size: 12.5px;
      font-weight: 600;
    }

    .slider-val {
      color: var(--primary);
      font-family: var(--font-mono);
      font-size: 12px;
      font-variant-numeric: tabular-nums;
    }

    input[type="range"] {
      width: 100%;
      accent-color: var(--primary);
      cursor: pointer;
    }

    .icon-svg {
      width: 18px;
      height: 18px;
      display: inline-block;
      flex-shrink: 0;
    }
    .icon-sm { width: 15px; height: 15px; }
    .icon-lg { width: 22px; height: 22px; }
    .text-primary { color: var(--primary); }
    .text-secondary { color: var(--secondary); }
  </style>
</head>
<body>
  <div class="app-shell">
    <!-- Top Studio Header -->
    <header class="studio-header">
      <div class="header-inner">
        <div class="brand-group">
          <div class="brand-icon">
            <svg class="icon-svg icon-lg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg>
          </div>
          <div class="brand-text">
            <div class="brand-title-row">
              <h1 class="brand-title">GlassForge</h1>
              <span id="env-badge" class="env-pill">Rust 1.100 · Native DWM · Win11</span>
            </div>
            <p class="brand-subtitle">macOS Tahoe Liquid Glass compositor &amp; DWM shell bridge</p>
          </div>
        </div>

        <div class="header-actions">
          <span id="master-status-badge" role="status" class="status-badge">
            <span class="status-dot"></span>
            <span id="master-status-text">3/3 DLLs Verified · 1.2 ms</span>
          </span>

          <button id="btn-restore" type="button" class="btn btn-secondary" title="Restores native Windows 11 taskbar and DWM defaults (Hotkey: Ctrl+Alt+Shift+R)">
            <span>Restore Win11 Shell</span>
          </button>

          <button id="btn-apply" type="button" class="btn btn-primary">
            <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l1.9 5.8L20 10.7l-5.8 1.9L12 18.5l-1.9-5.9L4 10.7l6.1-1.9L12 3z"/><path d="M5 3v4"/><path d="M19 17v4"/><path d="M3 5h4"/><path d="M17 19h4"/></svg>
            <span id="btn-apply-label">Apply Tahoe Glass</span>
          </button>
        </div>
      </div>
    </header>

    <!-- Main 2-Column Workbench -->
    <main class="workbench">
      <div class="workbench-grid">
        <!-- Left Column -->
        <aside class="col-stack">
          <!-- Rust & DLL Hook Pipeline Card -->
          <article class="card">
            <header class="card-header">
              <div>
                <h2 class="title-md">Rust &amp; DLL Hook Pipeline</h2>
                <p class="body-sm">Sequential Win32 &amp; DWM verification</p>
              </div>
              <span class="arch-badge">x64</span>
            </header>

            <div class="dll-list">
              <div class="dll-row" id="dll-row-0">
                <div class="dll-meta">
                  <span class="mono-sm">dwm_glass.dll</span>
                  <span class="body-sm">DirectComposition blur &amp; corners</span>
                </div>
                <span id="dll-status-0" class="dll-chip">0.8 ms</span>
              </div>

              <div class="dll-row" id="dll-row-1">
                <div class="dll-meta">
                  <span class="mono-sm">tahoe_dock.dll</span>
                  <span class="body-sm">Liquid glass dock &amp; taskbar hook</span>
                </div>
                <span id="dll-status-1" class="dll-chip">0.3 ms</span>
              </div>

              <div class="dll-row" id="dll-row-2">
                <div class="dll-meta">
                  <span class="mono-sm">menubar_hook.dll</span>
                  <span class="body-sm">Transparent top bar &amp; tray bridge</span>
                </div>
                <span id="dll-status-2" class="dll-chip">0.1 ms</span>
              </div>
            </div>

            <footer class="card-footer">
              <span id="verify-note" class="mono-sm body-sm" title="Real SHA-256 verification">SHA-256 OK</span>
              <button id="btn-verify" type="button" class="btn btn-secondary btn-sm">
                <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/><path d="m9 12 2 2 4-4"/></svg>
                <span>Verify Hook DLLs</span>
              </button>
            </footer>
          </article>

          <!-- Desktop Modules Section -->
          <section class="section-stack" aria-label="Desktop modules">
            <h2 class="title-md" style="padding: 0 4px;">Desktop Modules</h2>

            <label class="toggle-row">
              <div class="toggle-text">
                <span class="label-lg">Liquid Glass Windows</span>
                <span class="body-sm">Refractive backdrop &amp; specular rim</span>
              </div>
              <button id="switch-windows" type="button" role="switch" aria-checked="true" class="switch-btn">
                <span class="switch-thumb"></span>
              </button>
            </label>

            <label class="toggle-row">
              <div class="toggle-text">
                <span class="label-lg">Transparent Menu Bar</span>
                <span class="body-sm">Full-bleed Tahoe top bar &amp; controls</span>
              </div>
              <button id="switch-menubar" type="button" role="switch" aria-checked="true" class="switch-btn">
                <span class="switch-thumb"></span>
              </button>
            </label>

            <label class="toggle-row">
              <div class="toggle-text">
                <span class="label-lg">Tahoe Floating Dock</span>
                <span class="body-sm">Replaces Win11 taskbar with glass dock</span>
              </div>
              <button id="switch-dock" type="button" role="switch" aria-checked="true" class="switch-btn">
                <span class="switch-thumb"></span>
              </button>
            </label>

            <label class="toggle-row">
              <div class="toggle-text">
                <span class="label-lg">Clear Glass App Icons</span>
                <span class="body-sm">Uniform rounded-square glass icons</span>
              </div>
              <button id="switch-icons" type="button" role="switch" aria-checked="true" class="switch-btn">
                <span class="switch-thumb"></span>
              </button>
            </label>
          </section>
        </aside>

        <!-- Right Column -->
        <section class="col-stack">
          <!-- Profile Presets Row -->
          <div class="presets-grid">
            <div role="button" tabindex="0" data-preset="clear" class="preset-card active">
              <header class="preset-head">
                <h3 class="title-md">Clear Glass</h3>
                <span class="preset-badge">Active</span>
              </header>
              <p class="body-sm">All-clear translucent layers with bright specular edges.</p>
            </div>

            <div role="button" tabindex="0" data-preset="tinted" class="preset-card">
              <header class="preset-head">
                <h3 class="title-md">Tinted Mist</h3>
                <span class="preset-badge">Select</span>
              </header>
              <p class="body-sm">Wallpaper-sampled emerald tint for higher text legibility.</p>
            </div>

            <div role="button" tabindex="0" data-preset="midnight" class="preset-card">
              <header class="preset-head">
                <h3 class="title-md">Midnight Glass</h3>
                <span class="preset-badge">Select</span>
              </header>
              <p class="body-sm">Deep smoked glass with crisp rim highlights for night work.</p>
            </div>
          </div>

          <!-- Live Interactive macOS Tahoe Desktop Preview -->
          <div class="card card-compact">
            <div class="preview-header">
              <div class="preview-title-wrap">
                <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>
                <h2 class="title-md">Live Windows 11 Desktop Preview</h2>
              </div>
              <span id="preview-meta" class="mono-sm body-sm">2560×1440 · Clear Glass · 28 px blur</span>
            </div>

            <div id="desktop-stage" class="desktop-stage">
              <img src="/wallpaper.png" alt="Lake Tahoe alpine wallpaper" class="stage-wallpaper">

              <!-- Simulated Transparent Menu Bar -->
              <div id="preview-menubar" class="preview-menubar">
                <div class="mb-left">
                  <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="8"/><circle cx="12" cy="12" r="3" fill="currentColor"/></svg>
                  <span class="mb-app">Finder</span>
                  <span>File</span>
                  <span>Edit</span>
                  <span>View</span>
                  <span>Window</span>
                </div>
                <div class="mb-right">
                  <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><line x1="12" y1="20" x2="12.01" y2="20"/></svg>
                  <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><line x1="4" y1="21" x2="4" y2="14"/><line x1="4" y1="10" x2="4" y2="3"/><line x1="12" y1="21" x2="12" y2="12"/><line x1="12" y1="8" x2="12" y2="3"/><line x1="20" y1="21" x2="20" y2="16"/><line x1="20" y1="12" x2="20" y2="3"/></svg>
                  <span id="preview-clock">Fri 12:21 PM</span>
                </div>
              </div>

              <!-- Simulated Floating Windows Area -->
              <div class="stage-windows">
                <!-- Tahoe Finder Liquid Glass Window -->
                <div id="preview-window" class="preview-window tahoe-glass-surface" style="border-radius: 16px; background: rgba(248, 249, 250, 0.64); backdrop-filter: blur(28px);">
                  <div class="win-titlebar">
                    <div class="traffic-lights">
                      <span class="tl tl-r"></span>
                      <span class="tl tl-y"></span>
                      <span class="tl tl-g"></span>
                    </div>
                    <span>Tahoe Workspace</span>
                    <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="7"/><line x1="21" y1="21" x2="16.65" y2="16.65"/></svg>
                  </div>

                  <div class="win-body">
                    <div class="win-sidebar">
                      <span class="sb-heading">Favorites</span>
                      <div class="sb-item active">
                        <svg class="icon-svg icon-sm text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
                        <span>Projects</span>
                      </div>
                      <div class="sb-item">
                        <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
                        <span>Rust Crates</span>
                      </div>
                      <div class="sb-item">
                        <svg class="icon-svg icon-sm" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/></svg>
                        <span>Hook DLLs</span>
                      </div>
                    </div>

                    <div class="win-content">
                      <div class="win-content-head">
                        <span class="title-md" style="color: inherit;">glassforge-win11</span>
                        <span class="mono-sm">Cargo.toml</span>
                      </div>
                      <div class="crate-grid">
                        <div class="crate-tile">
                          <svg class="icon-svg text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/></svg>
                          <div class="crate-meta">
                            <span class="crate-name">dwm_glass</span>
                            <span id="preview-dwm-ms" class="crate-sub">1.2 ms</span>
                          </div>
                        </div>
                        <div class="crate-tile">
                          <svg class="icon-svg text-secondary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="7" height="7" rx="1"/><rect x="14" y="3" width="7" height="7" rx="1"/><rect x="14" y="14" width="7" height="7" rx="1"/><rect x="3" y="14" width="7" height="7" rx="1"/></svg>
                          <div class="crate-meta">
                            <span class="crate-name">tahoe_dock</span>
                            <span class="crate-sub">144 Hz</span>
                          </div>
                        </div>
                      </div>
                    </div>
                  </div>
                </div>

                <!-- Tahoe Control Center Glass Widget -->
                <div id="preview-control-center" class="preview-cc tahoe-glass-surface" style="border-radius: 16px; background: rgba(248, 249, 250, 0.64); backdrop-filter: blur(28px);">
                  <div class="cc-head">
                    <span>Control Center</span>
                    <span class="cc-ok">DWM OK</span>
                  </div>
                  <div class="cc-tiles">
                    <div class="cc-tile">
                      <svg class="icon-svg icon-sm text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M5 12.55a11 11 0 0 1 14.08 0"/><path d="M8.53 16.11a6 6 0 0 1 6.95 0"/><line x1="12" y1="20" x2="12.01" y2="20"/></svg>
                      <span>Studio 6E</span>
                    </div>
                    <div class="cc-tile">
                      <svg class="icon-svg icon-sm text-primary" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="6.5 6.5 17.5 17.5 12 23 12 1 17.5 6.5 6.5 17.5"/></svg>
                      <span>Connected</span>
                    </div>
                  </div>
                  <div class="cc-meter">
                    <div class="cc-meter-head">
                      <span>Display Refraction</span>
                      <span id="preview-refraction-val" class="mono-sm">28 px</span>
                    </div>
                    <div class="meter-track">
                      <div id="preview-refraction-bar" class="meter-fill" style="width: 58%;"></div>
                    </div>
                  </div>
                </div>
              </div>

              <!-- Simulated Tahoe Floating Dock -->
              <div class="stage-dock-wrap">
                <div id="preview-dock" class="preview-dock tahoe-glass-surface" style="background: rgba(248, 249, 250, 0.36); backdrop-filter: blur(28px);">
                  <div class="dock-icon">
                    <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>
                  </div>
                  <div class="dock-icon">
                    <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><polygon points="16.24 7.76 14.12 14.12 7.76 16.24 9.88 9.88 16.24 7.76"/></svg>
                  </div>
                  <div class="dock-icon">
                    <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="4 17 10 11 4 5"/><line x1="12" y1="19" x2="20" y2="19"/></svg>
                  </div>
                  <div class="dock-icon">
                    <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polyline points="16 18 22 12 16 6"/><polyline points="8 6 2 12 8 18"/></svg>
                  </div>
                  <div class="dock-sep"></div>
                  <div class="dock-icon studio">
                    <svg class="icon-svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 2 7 12 12 22 7 12 2"/><polyline points="2 12 12 17 22 12"/><polyline points="2 17 12 22 22 17"/></svg>
                  </div>
                </div>
              </div>
            </div>
          </div>

          <!-- Material Sliders Row -->
          <div class="sliders-grid">
            <label class="slider-card">
              <div class="slider-head">
                <span>Glass Blur Sigma</span>
                <span id="val-blur" class="slider-val">28 px</span>
              </div>
              <input id="slider-blur" type="range" min="4" max="48" value="28" step="1">
            </label>

            <label class="slider-card">
              <div class="slider-head">
                <span>Window Corner Radius</span>
                <span id="val-radius" class="slider-val">16 px</span>
              </div>
              <input id="slider-radius" type="range" min="8" max="24" value="16" step="4" list="radius-ticks">
              <datalist id="radius-ticks">
                <option value="8"></option>
                <option value="12"></option>
                <option value="16"></option>
                <option value="20"></option>
                <option value="24"></option>
              </datalist>
            </label>

            <label class="slider-card">
              <div class="slider-head">
                <span>Glass Tint Opacity</span>
                <span id="val-opacity" class="slider-val">64 %</span>
              </div>
              <input id="slider-opacity" type="range" min="20" max="85" value="64" step="1">
            </label>
          </div>
        </section>
      </div>
    </main>
  </div>

  <script>
    (function () {
      var state = {
        preset: 'clear',
        blur: 28,
        radius: 16,
        opacity: 64,
        windows: true,
        menubar: true,
        dock: true,
        clearIcons: true,
        applied: false,
        resolution: '2560×1440'
      };

      var presetConfigs = {
        clear: { label: 'Clear Glass', rgb: '248, 249, 250', dark: false, blur: 28, opacity: 64 },
        tinted: { label: 'Tinted Mist', rgb: '218, 230, 215', dark: false, blur: 32, opacity: 70 },
        midnight: { label: 'Midnight Glass', rgb: '17, 20, 21', dark: true, blur: 24, opacity: 74 }
      };

      function postIpc(msg) {
        if (window.ipc && typeof window.ipc.postMessage === 'function') {
          window.ipc.postMessage(JSON.stringify(msg));
        }
      }

      var previewWindow = document.getElementById('preview-window');
      var previewCC = document.getElementById('preview-control-center');
      var previewDock = document.getElementById('preview-dock');
      var previewMenubar = document.getElementById('preview-menubar');
      var previewMeta = document.getElementById('preview-meta');
      var previewRefractionVal = document.getElementById('preview-refraction-val');
      var previewRefractionBar = document.getElementById('preview-refraction-bar');
      var previewClock = document.getElementById('preview-clock');
      var previewDwmMs = document.getElementById('preview-dwm-ms');

      var sliderBlur = document.getElementById('slider-blur');
      var sliderRadius = document.getElementById('slider-radius');
      var sliderOpacity = document.getElementById('slider-opacity');
      var valBlur = document.getElementById('val-blur');
      var valRadius = document.getElementById('val-radius');
      var valOpacity = document.getElementById('val-opacity');

      var btnApplyLabel = document.getElementById('btn-apply-label');
      var masterStatusBadge = document.getElementById('master-status-badge');
      var masterStatusText = document.getElementById('master-status-text');
      var verifyNote = document.getElementById('verify-note');
      var envBadge = document.getElementById('env-badge');

      function updateClock() {
        var now = new Date();
        var days = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
        var h = now.getHours();
        var ampm = h >= 12 ? 'PM' : 'AM';
        h = h % 12 || 12;
        var m = String(now.getMinutes()).padStart(2, '0');
        previewClock.textContent = days[now.getDay()] + ' ' + h + ':' + m + ' ' + ampm;
      }
      updateClock();
      setInterval(updateClock, 5000);

      function syncPresetCards() {
        document.querySelectorAll('.preset-card').forEach(function (c) {
          var badge = c.querySelector('.preset-badge');
          if (c.getAttribute('data-preset') === state.preset) {
            c.classList.add('active');
            badge.textContent = 'Active';
          } else {
            c.classList.remove('active');
            badge.textContent = 'Select';
          }
        });
      }

      function syncSwitchEl(id, val) {
        var btn = document.getElementById(id);
        if (btn) btn.setAttribute('aria-checked', val ? 'true' : 'false');
      }

      function updatePreview() {
        var cfg = presetConfigs[state.preset] || presetConfigs.clear;
        var alpha = (state.opacity / 100).toFixed(2);
        var bg = 'rgba(' + cfg.rgb + ', ' + alpha + ')';
        var blurCss = state.windows ? 'blur(' + state.blur + 'px)' : 'none';

        previewWindow.style.background = bg;
        previewWindow.style.backdropFilter = blurCss;
        previewWindow.style.webkitBackdropFilter = blurCss;
        previewWindow.style.borderRadius = state.radius + 'px';
        previewWindow.style.opacity = state.windows ? '1' : '0.35';

        previewCC.style.background = bg;
        previewCC.style.backdropFilter = blurCss;
        previewCC.style.webkitBackdropFilter = blurCss;
        previewCC.style.borderRadius = state.radius + 'px';

        previewDock.style.background = bg;
        previewDock.style.backdropFilter = 'blur(' + state.blur + 'px)';
        previewDock.style.webkitBackdropFilter = 'blur(' + state.blur + 'px)';
        previewDock.style.opacity = state.dock ? '1' : '0';

        previewMenubar.style.opacity = state.menubar ? '1' : '0';

        [previewWindow, previewCC, previewDock].forEach(function (el) {
          if (cfg.dark) {
            el.classList.add('tahoe-glass-dark');
            el.classList.remove('tahoe-glass-surface');
          } else {
            el.classList.add('tahoe-glass-surface');
            el.classList.remove('tahoe-glass-dark');
          }
        });

        var dockIcons = document.querySelectorAll('.dock-icon');
        dockIcons.forEach(function (icon) {
          if (icon.classList.contains('studio')) return;
          if (state.clearIcons) {
            icon.style.background = cfg.dark ? 'rgba(255, 255, 255, 0.16)' : 'rgba(255, 255, 255, 0.42)';
            icon.style.color = cfg.dark ? '#E1E3E4' : '#191C1D';
          } else {
            icon.style.background = 'rgba(0, 101, 44, 0.78)';
            icon.style.color = '#FFFFFF';
          }
        });

        sliderBlur.value = state.blur;
        sliderRadius.value = state.radius;
        sliderOpacity.value = state.opacity;
        valBlur.textContent = state.blur + ' px';
        valRadius.textContent = state.radius + ' px';
        valOpacity.textContent = state.opacity + ' %';
        previewRefractionVal.textContent = state.blur + ' px';
        previewRefractionBar.style.width = Math.round((state.blur / 48) * 100) + '%';
        previewMeta.textContent = state.resolution + ' · ' + cfg.label + ' · ' + state.blur + ' px blur';

        syncPresetCards();
        syncSwitchEl('switch-windows', state.windows);
        syncSwitchEl('switch-menubar', state.menubar);
        syncSwitchEl('switch-dock', state.dock);
        syncSwitchEl('switch-icons', state.clearIcons);
      }

      function pushConfigToRust() {
        postIpc({
          cmd: 'update_config',
          preset: state.preset,
          blur: state.blur,
          radius: state.radius,
          opacity: state.opacity,
          windows: state.windows,
          menubar: state.menubar,
          dock: state.dock,
          clearIcons: state.clearIcons
        });
      }

      window.__glassforgeSync = function (payload) {
        if (!payload) return;
        if (payload.resolution) state.resolution = payload.resolution;
        if (payload.envBadge && envBadge) envBadge.textContent = payload.envBadge;

        if (payload.config) {
          state.preset = payload.config.preset || 'clear';
          state.blur = payload.config.blur;
          state.radius = payload.config.radius;
          state.opacity = payload.config.opacity;
          state.windows = !!payload.config.windows;
          state.menubar = !!payload.config.menubar;
          state.dock = !!payload.config.dock;
          state.clearIcons = !!payload.config.clearIcons;
          state.applied = !!payload.config.applied;
        }

        if (payload.telemetry) {
          var t = payload.telemetry;
          var hashes = [];
          (t.dlls || []).forEach(function (d, idx) {
            var chip = document.getElementById('dll-status-' + idx);
            if (chip) {
              if (d.verified) {
                chip.textContent = d.latency_ms.toFixed(1) + ' ms';
                chip.classList.remove('missing');
              } else {
                chip.textContent = 'Missing';
                chip.classList.add('missing');
              }
            }
            if (idx === 0 && previewDwmMs && d.verified) {
              previewDwmMs.textContent = d.latency_ms.toFixed(1) + ' ms';
            }
            hashes.push(d.name + ': ' + d.sha256_short);
          });

          verifyNote.textContent = t.sha_ok ? 'SHA-256 OK' : 'DLL Check Failed';
          verifyNote.title = hashes.join('\n');

          if (!t.sha_ok) {
            masterStatusBadge.classList.add('warn');
            masterStatusText.textContent = t.verified_count + '/' + t.total_count + ' DLLs Ready';
          } else {
            masterStatusBadge.classList.remove('warn');
            if (t.applied) {
              btnApplyLabel.textContent = 'Tahoe Glass Active';
              masterStatusText.textContent = t.verified_count + '/' + t.total_count + ' DLLs Hooked · ' + t.total_latency_ms.toFixed(1) + ' ms';
            } else if (payload.restored) {
              btnApplyLabel.textContent = 'Apply Tahoe Glass';
              masterStatusText.textContent = 'Win11 Shell Restored';
            } else {
              btnApplyLabel.textContent = 'Apply Tahoe Glass';
              masterStatusText.textContent = t.verified_count + '/' + t.total_count + ' DLLs Verified · ' + t.total_latency_ms.toFixed(1) + ' ms';
            }
          }
        }

        updatePreview();
      };

      document.querySelectorAll('.preset-card').forEach(function (card) {
        function selectPreset() {
          var key = card.getAttribute('data-preset');
          state.preset = key;
          var cfg = presetConfigs[key];
          state.blur = cfg.blur;
          state.opacity = cfg.opacity;
          updatePreview();
          pushConfigToRust();
        }
        card.addEventListener('click', selectPreset);
        card.addEventListener('keydown', function (e) {
          if (e.key === 'Enter' || e.key === ' ') {
            e.preventDefault();
            selectPreset();
          }
        });
      });

      function bindSwitch(id, prop) {
        var btn = document.getElementById(id);
        btn.addEventListener('click', function () {
          state[prop] = !state[prop];
          updatePreview();
          pushConfigToRust();
        });
      }

      bindSwitch('switch-windows', 'windows');
      bindSwitch('switch-menubar', 'menubar');
      bindSwitch('switch-dock', 'dock');
      bindSwitch('switch-icons', 'clearIcons');

      sliderBlur.addEventListener('input', function (e) {
        state.blur = Number(e.target.value);
        updatePreview();
        pushConfigToRust();
      });
      sliderRadius.addEventListener('input', function (e) {
        state.radius = Number(e.target.value);
        updatePreview();
        pushConfigToRust();
      });
      sliderOpacity.addEventListener('input', function (e) {
        state.opacity = Number(e.target.value);
        updatePreview();
        pushConfigToRust();
      });

      document.getElementById('btn-verify').addEventListener('click', function () {
        verifyNote.textContent = 'Checking…';
        postIpc({ cmd: 'verify' });
      });

      document.getElementById('btn-apply').addEventListener('click', function () {
        postIpc({ cmd: 'apply' });
      });

      document.getElementById('btn-restore').addEventListener('click', function () {
        postIpc({ cmd: 'restore' });
      });

      updatePreview();
      postIpc({ cmd: 'init' });
    })();
  </script>
</body>
</html>
"##
    .to_string()
}
