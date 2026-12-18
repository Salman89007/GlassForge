pub const STUDIO_CSS: &str = r##"
:root {
  /* Canonical GlassForge Light Design System Palette */
  --primary: #00652C;
  --on-primary: #FFFFFF;
  --primary-container: #15803D;
  --on-primary-container: #D3FFD5;
  --secondary: #AC3400;
  --on-secondary: #FFFFFF;
  --secondary-container: #FD6B36;
  --on-secondary-container: #5D1900;
  --tertiary: #97344A;
  --on-tertiary: #FFFFFF;
  --error: #BA1A1A;
  --on-error: #FFFFFF;
  --error-container: #FFDAD6;
  --on-error-container: #93000A;
  --background: #F8F9FA;
  --on-background: #191C1D;
  --surface: #F8F9FA;
  --surface-dim: #D9DADB;
  --surface-bright: #FFFFFF;
  --surface-lowest: #FFFFFF;
  --surface-low: #F3F4F5;
  --surface-container: #EDEEEF;
  --surface-high: #E7E8E9;
  --surface-highest: #E1E3E4;
  --on-surface: #191C1D;
  --surface-variant: #DAE6D7;
  --on-surface-variant: #3F493F;
  --outline: #6F7A6E;
  --outline-variant: #BECABC;
  --inverse-surface: #2E3132;
  --inverse-on-surface: #F0F1F2;

  /* Canonical GlassForge Dark Design System Palette (for Dark Liquid Glass surfaces) */
  --dark-primary: #79DB8D;
  --dark-on-primary: #003916;
  --dark-secondary: #FFB59D;
  --dark-tertiary: #FFB2BD;
  --dark-error: #FFB4AB;
  --dark-surface: #111415;
  --dark-surface-lowest: #0C0F10;
  --dark-surface-low: #191C1D;
  --dark-surface-container: #1D2021;
  --dark-surface-high: #282A2B;
  --dark-surface-highest: #323536;
  --dark-on-surface: #E1E3E4;
  --dark-surface-variant: #3F493F;
  --dark-on-surface-variant: #BECABC;
  --dark-outline: #889487;
  --dark-outline-variant: #3F493F;

  /* Active Accent (synced with System Accent swatches) */
  --accent: #00652C;
  --accent-dark: #79DB8D;
  --accent-soft: #DAE6D7;

  /* Typography */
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

.view-page { display: none; min-height: 100vh; flex-direction: column; background: var(--surface); }
.view-page.active { display: flex; }
.hidden { display: none !important; }

/* Header */
.studio-header {
  background: var(--surface-lowest);
  border-bottom: 1px solid var(--outline-variant);
  padding: 10px 24px;
  position: sticky;
  top: 0;
  z-index: 40;
}

.header-inner {
  max-width: 1280px;
  margin: 0 auto;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
}

.brand-group { display: flex; align-items: center; gap: 14px; }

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

.brand-text { display: flex; flex-direction: column; gap: 3px; }
.brand-title-row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }

.brand-title {
  font-family: var(--font-display);
  font-size: 18px;
  line-height: 24px;
  letter-spacing: -0.1px;
  font-weight: 700;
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

.brand-subtitle { font-size: 13px; line-height: 18px; color: var(--on-surface-variant); }
.header-actions { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }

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
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.status-badge.warn, .status-badge.ejected {
  background: var(--error-container);
  color: var(--on-error-container);
}

.status-dot { width: 8px; height: 8px; border-radius: 9999px; background: currentColor; }

/* Buttons */
.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  padding: 8px 15px;
  border-radius: 10px;
  font-family: var(--font-body);
  font-size: 13.5px;
  line-height: 18px;
  font-weight: 600;
  cursor: pointer;
  text-decoration: none;
  transition: background-color 120ms ease-out, border-color 120ms ease-out, color 120ms ease-out, transform 120ms ease-out;
}
.btn:active { transform: scale(0.98); }
.btn-full { width: 100%; }

.btn-secondary {
  background: var(--surface-lowest);
  color: var(--on-surface);
  border: 1px solid var(--outline-variant);
}
.btn-secondary:hover { background: var(--surface-low); border-color: var(--primary); }

.btn-soft {
  background: var(--surface-low);
  color: var(--on-surface);
  border: 1px solid var(--outline-variant);
}
.btn-soft:hover { background: var(--surface-container); }

.btn-primary {
  background: var(--primary);
  color: var(--on-primary);
  border: 1px solid transparent;
}
.btn-primary:hover { background: var(--primary-container); }

.btn-danger {
  background: var(--error-container);
  color: var(--on-error-container);
  border: 1px solid transparent;
}
.btn-danger:hover { background: var(--error); color: var(--on-error); }

.btn-sm { padding: 6px 12px; font-size: 12px; line-height: 16px; gap: 5px; }
.btn-xs { padding: 4px 10px; font-size: 12px; line-height: 14px; gap: 4px; border-radius: 6px; }

/* Main Containers */
.workbench { flex: 1; padding: 20px 24px 28px; }
.container-xl { max-width: 1280px; margin: 0 auto; }

.workbench-grid {
  display: grid;
  grid-template-columns: 358px 1fr;
  gap: 22px;
  align-items: start;
}
.detail-grid {
  display: grid;
  grid-template-columns: 1.35fr 1fr;
  gap: 22px;
  align-items: start;
}
.tray-grid {
  display: grid;
  grid-template-columns: 1.08fr 1fr;
  gap: 22px;
  align-items: start;
}
.metrics-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 14px;
}
.grid-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; }
.grid-3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 14px; }

@media (max-width: 1020px) {
  .workbench-grid, .detail-grid, .tray-grid { grid-template-columns: 1fr; }
  .metrics-grid { grid-template-columns: repeat(2, 1fr); }
}

.col-stack { display: flex; flex-direction: column; gap: 18px; }
.section-stack { display: flex; flex-direction: column; gap: 8px; }

/* Cards */
.card {
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
  border-radius: 16px;
  padding: 18px 20px;
  box-shadow: 0 1px 2px rgba(25, 28, 29, 0.05);
  display: flex;
  flex-direction: column;
  gap: 14px;
}
.card-compact { padding: 14px 16px; gap: 12px; }
.card-header { display: flex; align-items: flex-start; justify-content: space-between; gap: 8px; }
.card-header-center { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.card-footer {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding-top: 10px;
  border-top: 1px solid var(--surface-high);
}

.headline-md { font-family: var(--font-display); font-size: 17px; line-height: 22px; font-weight: 700; color: var(--on-surface); }
.title-md { font-family: var(--font-display); font-size: 15px; line-height: 20px; font-weight: 600; color: var(--on-surface); }
.label-lg { font-size: 14px; line-height: 18px; font-weight: 600; color: var(--on-surface); }
.label-md { font-size: 12.5px; line-height: 16px; font-weight: 600; color: var(--on-surface); }
.label-sm { font-size: 12px; line-height: 14px; font-weight: 500; color: var(--on-surface-variant); }
.body-sm { font-size: 13px; line-height: 18px; color: var(--on-surface-variant); }
.mono-sm { font-family: var(--font-mono); font-size: 12px; line-height: 16px; font-weight: 500; font-variant-numeric: tabular-nums; }
.truncate { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.arch-badge {
  padding: 3px 9px;
  border-radius: 9999px;
  background: var(--surface-low);
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--on-surface-variant);
}

.select-input {
  width: 100%;
  border-radius: 10px;
  border: 1px solid var(--outline-variant);
  background: var(--surface-low);
  padding: 7px 10px;
  font-family: var(--font-mono);
  font-size: 12px;
  color: var(--on-surface);
  cursor: pointer;
}
.select-input:focus { outline: 2px solid var(--primary); outline-offset: 1px; }

.service-box, .dll-row {
  padding: 9px 11px;
  border-radius: 10px;
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.dll-link {
  text-decoration: none;
  color: inherit;
  cursor: pointer;
  transition: border-color 120ms ease-out, background-color 120ms ease-out;
}
.dll-link:hover { border-color: var(--primary); background: var(--surface-lowest); }
.dll-meta { display: flex; flex-direction: column; gap: 2px; min-width: 0; }

.dll-chip {
  padding: 3px 9px;
  border-radius: 9999px;
  background: var(--surface-variant);
  color: var(--primary);
  font-size: 11.5px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.dll-chip.ejected, .dll-chip.missing { background: var(--error-container); color: var(--on-error-container); }
.dll-chip.muted { background: var(--surface-high); color: var(--on-surface-variant); }

/* Switches */
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  padding: 12px 15px;
  border-radius: 10px;
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
  cursor: pointer;
  transition: border-color 120ms ease-out;
}
.toggle-row:hover { border-color: var(--primary); }
.toggle-row-sm { padding: 9px 12px; background: var(--surface-low); }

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
.switch-btn[aria-checked="true"] { background: var(--primary); }
.switch-thumb {
  pointer-events: none;
  display: inline-block;
  height: 20px;
  width: 20px;
  border-radius: 9999px;
  background: var(--surface-bright);
  box-shadow: 0 1px 2px rgba(25, 28, 29, 0.22);
  transform: translateX(0px);
  transition: transform 120ms ease-out;
}
.switch-btn[aria-checked="true"] .switch-thumb { transform: translateX(20px); background: var(--on-primary); }

.switch-sm { height: 20px; width: 36px; }
.switch-sm .switch-thumb { height: 16px; width: 16px; }
.switch-sm[aria-checked="true"] .switch-thumb { transform: translateX(16px); }

/* Presets */
.preset-card {
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  border-radius: 16px;
  padding: 14px 16px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 5px;
  transition: background-color 120ms ease-out, border-color 120ms ease-out;
}
.preset-card:hover { background: var(--surface-lowest); border-color: var(--primary); }
.preset-card.active { background: var(--surface-lowest); border: 2px solid var(--primary); padding: 13px 15px; }
.preset-badge { font-size: 12px; font-weight: 600; color: var(--on-surface-variant); }
.preset-card.active .preset-badge { color: var(--primary); }

/* Segmented Pills */
.seg-group {
  display: inline-flex;
  padding: 3px;
  border-radius: 10px;
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  gap: 3px;
}
.seg-btn {
  border: none;
  background: transparent;
  padding: 4px 10px;
  border-radius: 6px;
  font-family: var(--font-body);
  font-size: 12px;
  font-weight: 600;
  color: var(--on-surface-variant);
  cursor: pointer;
  transition: background-color 120ms ease-out, color 120ms ease-out;
}
.seg-btn:hover { color: var(--on-surface); }
.seg-btn.active { background: var(--primary); color: var(--on-primary); }
.seg-group-stretch { display: flex; width: 100%; }
.seg-group-stretch .seg-btn { flex: 1; padding: 4px 6px; }

/* Accent Swatches (exact GlassForge palette tokens) */
.swatch-row { display: flex; align-items: center; gap: 10px; }
.accent-swatch {
  width: 24px;
  height: 24px;
  border-radius: 9999px;
  border: 2px solid transparent;
  cursor: pointer;
  transition: transform 120ms ease-out, box-shadow 120ms ease-out;
}
.accent-swatch.active { box-shadow: 0 0 0 2px var(--surface-bright), 0 0 0 4px var(--swatch-color); transform: scale(1.06); }
.sw-emerald { background: #00652C; --swatch-color: #00652C; }
.sw-amber { background: #AC3400; --swatch-color: #AC3400; }
.sw-berry { background: #97344A; --swatch-color: #97344A; }
.sw-graphite { background: #2E3132; --swatch-color: #2E3132; }

/* Desktop Preview Stage (460px fixed stage with full-height auto-fit window grid) */
.desktop-stage {
  position: relative;
  width: 100%;
  height: 460px;
  border-radius: 16px;
  overflow: hidden;
  border: 1px solid var(--outline-variant);
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}
.stage-tray { height: auto; min-height: 495px; justify-content: flex-start; }

.stage-wallpaper { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; }

.preview-menubar {
  position: relative;
  z-index: 15;
  padding: 5px 14px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--dark-on-surface);
  background: rgba(17, 20, 21, 0.68);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  transition: opacity 240ms cubic-bezier(0.2, 0, 0, 1);
  flex-shrink: 0;
}
.mb-left, .mb-right { display: flex; align-items: center; gap: 12px; font-size: 12.5px; }
.mb-right { gap: 6px; font-variant-numeric: tabular-nums; }
.mb-app { font-weight: 600; }

.mb-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 3px 5px;
  border-radius: 6px;
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  transition: background-color 120ms ease-out, opacity 120ms ease-out;
}
.mb-icon-btn:hover { background: rgba(225, 227, 228, 0.16); }

/* Menu Bar Control Center Quick-Settings Popover */
.mb-cc-popover {
  position: absolute;
  top: 38px;
  right: 12px;
  z-index: 30;
  width: 268px;
  border-radius: 18px;
  padding: 10px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  background: rgba(248, 249, 250, 0.88);
  backdrop-filter: blur(28px);
  -webkit-backdrop-filter: blur(28px);
}
.mb-cc-popover.tahoe-glass-dark {
  background: rgba(17, 20, 21, 0.88);
}
.pop-tiles { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
.pop-tile {
  padding: 7px 6px;
  border-radius: 10px;
  border: 1px solid rgba(190, 202, 188, 0.35);
  background: rgba(255, 255, 255, 0.80);
  color: var(--on-surface);
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 3px;
  cursor: pointer;
  transition: background-color 120ms ease-out;
  min-width: 0;
}
.pop-tile:hover { background: var(--surface-bright); }
.tahoe-glass-dark .pop-tile {
  background: rgba(40, 42, 43, 0.82);
  border-color: rgba(63, 73, 63, 0.65);
  color: var(--dark-on-surface);
}
.tahoe-glass-dark .pop-tile:hover { background: var(--dark-surface-highest); }

.pop-settings-btn {
  width: 100%;
  padding: 7px 10px;
  border-radius: 10px;
  border: 1px solid rgba(190, 202, 188, 0.35);
  background: rgba(255, 255, 255, 0.82);
  color: var(--on-surface);
  font-size: 12px;
  font-weight: 600;
  display: flex;
  align-items: center;
  justify-content: space-between;
  cursor: pointer;
  transition: background-color 120ms ease-out;
}
.pop-settings-btn:hover { background: var(--surface-bright); }
.tahoe-glass-dark .pop-settings-btn {
  background: rgba(40, 42, 43, 0.82);
  border-color: rgba(63, 73, 63, 0.65);
  color: var(--dark-on-surface);
}

/* Auto-fit Floating Windows Area (fills entire stage below Menu Bar!) */
.stage-windows {
  position: relative;
  z-index: 10;
  flex: 1;
  min-height: 0;
  padding: 14px;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(195px, 1fr));
  grid-auto-rows: 1fr;
  gap: 10px;
  align-items: stretch;
}

.tahoe-glass-surface {
  box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.55), 0 16px 40px -12px rgba(17, 20, 21, 0.30);
  border: 1px solid rgba(225, 227, 228, 0.45);
  color: var(--on-surface);
}
.tahoe-glass-dark {
  box-shadow: inset 0 1px 0 0 rgba(225, 227, 228, 0.18), 0 18px 42px -12px rgba(12, 15, 16, 0.62);
  border: 1px solid rgba(63, 73, 63, 0.65);
  color: var(--dark-on-surface);
}
.tahoe-glass-dark .text-primary { color: var(--accent-dark); }
.tahoe-glass-dark .text-secondary { color: var(--dark-secondary); }
.tahoe-glass-dark .body-sm, .tahoe-glass-dark .label-sm { color: var(--dark-on-surface-variant); }
.tahoe-glass-dark .title-md, .tahoe-glass-dark .label-md { color: var(--dark-on-surface); }

.preview-window {
  overflow: hidden;
  display: flex;
  flex-direction: column;
  min-height: 0;
  transition: opacity 220ms cubic-bezier(0.2, 0, 0, 1), border-radius 200ms ease, background-color 200ms ease;
}
.win-maximized { grid-column: 1 / -1; grid-row: 1 / -1; }

.win-titlebar {
  padding: 8px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  border-bottom: 1px solid rgba(190, 202, 188, 0.28);
  font-size: 12px;
  font-weight: 600;
  flex-shrink: 0;
}
.tahoe-glass-dark .win-titlebar { border-bottom-color: rgba(63, 73, 63, 0.60); }

.traffic-lights { display: flex; align-items: center; gap: 5px; flex-shrink: 0; }
.tl {
  width: 14px;
  height: 14px;
  border-radius: 9999px;
  border: none;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 9.5px;
  font-weight: 700;
  line-height: 1;
  cursor: pointer;
  transition: transform 120ms ease-out;
}
.tl:hover { transform: scale(1.24); }
.tl-r { background: var(--error); color: var(--on-error); }
.tl-y { background: var(--secondary-container); color: var(--on-secondary-container); }
.tl-g { background: var(--primary-container); color: var(--on-primary-container); }

.win-body { display: grid; grid-template-columns: 112px 1fr; flex: 1; min-height: 0; overflow: hidden; }
.win-sidebar {
  padding: 9px 7px;
  border-right: 1px solid rgba(190, 202, 188, 0.28);
  background: rgba(255, 255, 255, 0.30);
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.tahoe-glass-dark .win-sidebar { background: rgba(25, 28, 29, 0.55); border-right-color: rgba(63, 73, 63, 0.55); }
.sb-heading { font-size: 11px; font-weight: 600; opacity: 0.72; padding: 0 6px 2px; }
.sb-item { padding: 4px 6px; border-radius: 6px; display: flex; align-items: center; gap: 5px; font-size: 11.5px; }
.sb-item.active { background: rgba(255, 255, 255, 0.65); font-weight: 600; }
.tahoe-glass-dark .sb-item.active { background: rgba(50, 53, 54, 0.80); }

.win-content { padding: 11px; display: flex; flex-direction: column; gap: 8px; flex: 1; min-height: 0; overflow: hidden; }
.win-pane {
  flex: 1;
  padding: 11px;
  display: flex;
  flex-direction: column;
  gap: 7px;
  min-height: 0;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.45);
}
.tahoe-glass-dark .win-pane { background: rgba(12, 15, 16, 0.45); }

.crate-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
.crate-tile {
  padding: 7px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.64);
  border: 1px solid rgba(225, 227, 228, 0.45);
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
.tahoe-glass-dark .crate-tile { background: rgba(29, 32, 33, 0.75); border-color: rgba(63, 73, 63, 0.60); }
.crate-name { font-size: 11.5px; font-weight: 600; display: block; }
.crate-sub { font-family: var(--font-mono); font-size: 11px; opacity: 0.78; display: block; }

.term-body {
  flex: 1;
  padding: 11px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: 11.5px;
  background: rgba(255, 255, 255, 0.50);
  min-height: 0;
  overflow: hidden;
}
.tahoe-glass-dark .term-body { background: rgba(12, 15, 16, 0.52); }

.url-bar {
  padding: 4px 10px;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.76);
  border: 1px solid rgba(190, 202, 188, 0.40);
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--on-surface-variant);
}
.tahoe-glass-dark .url-bar {
  background: rgba(29, 32, 33, 0.80);
  border-color: rgba(63, 73, 63, 0.65);
  color: var(--dark-on-surface-variant);
}

/* Interactive System Settings Tabs inside Preview */
.settings-tabs { display: flex; align-items: center; gap: 4px; overflow-x: auto; flex-shrink: 0; }
.settings-tab-btn {
  padding: 4px 8px;
  border-radius: 6px;
  border: none;
  background: rgba(255, 255, 255, 0.72);
  color: var(--on-surface);
  font-size: 11.5px;
  font-weight: 600;
  display: inline-flex;
  align-items: center;
  gap: 4px;
  cursor: pointer;
  flex-shrink: 0;
  transition: background-color 120ms ease-out, color 120ms ease-out;
}
.tahoe-glass-dark .settings-tab-btn { background: rgba(40, 42, 43, 0.78); color: var(--dark-on-surface); }
.settings-tab-btn.active { background: var(--primary); color: var(--on-primary); }
.tahoe-glass-dark .settings-tab-btn.active { background: var(--dark-primary); color: var(--dark-on-primary); }

.settings-row {
  padding: 8px 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.74);
  border: 1px solid rgba(190, 202, 188, 0.35);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.tahoe-glass-dark .settings-row {
  background: rgba(29, 32, 33, 0.78);
  border-color: rgba(63, 73, 63, 0.60);
}
.settings-panel { display: flex; flex-direction: column; gap: 6px; flex: 1; min-height: 0; overflow: hidden; }

/* Control Center Widget (Single Mode) */
.preview-cc { padding: 14px; display: flex; flex-direction: column; gap: 10px; min-height: 0; overflow: hidden; }
.cc-tiles-3 { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; }
.cc-tile-btn {
  padding: 8px 7px;
  border-radius: 10px;
  border: 1px solid rgba(190, 202, 188, 0.30);
  background: rgba(255, 255, 255, 0.72);
  color: inherit;
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 11.5px;
  font-weight: 600;
  cursor: pointer;
  min-width: 0;
  transition: background-color 120ms ease-out;
}
.cc-tile-btn:hover { background: var(--surface-bright); }
.tahoe-glass-dark .cc-tile-btn, .tahoe-glass-dark .cc-meter {
  background: rgba(29, 32, 33, 0.76);
  border-color: rgba(63, 73, 63, 0.60);
}
.cc-meter { padding: 9px; border-radius: 10px; background: rgba(255, 255, 255, 0.72); display: flex; flex-direction: column; gap: 6px; }
.meter-track { height: 7px; width: 100%; border-radius: 9999px; background: var(--surface-highest); overflow: hidden; }
.tahoe-glass-dark .meter-track { background: var(--dark-surface-highest); }
.meter-fill { height: 100%; border-radius: 9999px; background: var(--accent); transition: width 120ms ease-out; }

/* Preview Classic macOS Dock (absolute floating when auto-hide ON so ZERO empty strip!) */
.dock-wrap-bottom { position: relative; z-index: 20; padding-bottom: 8px; display: flex; justify-content: center; flex-shrink: 0; }
.dock-wrap-bottom-float { position: absolute; bottom: 0; left: 0; right: 0; z-index: 20; padding-bottom: 4px; display: flex; justify-content: center; pointer-events: none; }
.dock-wrap-bottom-float > * { pointer-events: auto; }
.dock-wrap-left { position: absolute; left: 8px; top: 44px; bottom: 8px; z-index: 20; display: flex; align-items: center; }
.dock-wrap-right { position: absolute; right: 8px; top: 44px; bottom: 8px; z-index: 20; display: flex; align-items: center; }

.preview-dock {
  padding: 5px 9px;
  border-radius: 18px;
  display: flex;
  flex-direction: row;
  align-items: flex-end;
  gap: 7px;
  transition: opacity 240ms cubic-bezier(0.2, 0, 0, 1), transform 240ms cubic-bezier(0.2, 0, 0, 1), background-color 200ms ease;
}
.preview-dock.vertical { flex-direction: column; align-items: center; padding: 9px 5px; gap: 5px; }

.dock-slot-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  background: transparent;
  border: none;
  cursor: pointer;
  padding: 0;
  transition: transform 160ms ease;
}
.classic-dock-icon {
  width: 40px;
  height: 40px;
  border-radius: 10px;
  border: 1px solid rgba(255, 255, 255, 0.55);
  box-shadow: 0 2px 6px rgba(17, 20, 21, 0.16);
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--on-primary);
  transition: transform 160ms cubic-bezier(0.2, 0.8, 0.2, 1), width 160ms ease, height 160ms ease;
}
.d-finder { background: linear-gradient(180deg, #38BDF8 0%, #2563EB 100%); }
.d-safari { background: linear-gradient(180deg, #22D3EE 0%, #3B82F6 100%); }
.d-term { background: var(--inverse-surface); color: var(--inverse-on-surface); }
.d-notes { background: linear-gradient(180deg, #FCD34D 0%, #F59E0B 100%); color: var(--on-surface); }
.d-settings { background: linear-gradient(180deg, #A1A1AA 0%, #52525B 100%); }
.d-glassforge { background: var(--accent); color: var(--on-primary); }
.d-trash { background: var(--surface-highest); color: var(--on-surface); border-color: var(--outline-variant); }

.classic-dock-icon.clear-style {
  background: rgba(248, 249, 250, 0.48) !important;
  color: var(--on-surface) !important;
  border-color: rgba(190, 202, 188, 0.65);
}
.tahoe-glass-dark .classic-dock-icon.clear-style {
  background: rgba(50, 53, 54, 0.48) !important;
  color: var(--dark-on-surface) !important;
  border-color: rgba(190, 202, 188, 0.25);
}
.classic-dock-icon.d-glassforge {
  background: var(--accent) !important;
  color: var(--on-primary) !important;
}

.dock-dot { width: 4px; height: 4px; border-radius: 9999px; background: var(--on-surface); }
.tahoe-glass-dark .dock-dot { background: var(--dark-on-surface); }
.dock-dot.off { background: transparent !important; }
.dock-sep-v { width: 1px; height: 30px; margin-bottom: 5px; background: rgba(25, 28, 29, 0.25); }
.dock-sep-h { height: 1px; width: 28px; margin: 3px 0; background: rgba(25, 28, 29, 0.25); }
.tahoe-glass-dark .dock-sep-v, .tahoe-glass-dark .dock-sep-h { background: rgba(225, 227, 228, 0.25); }

/* Sliders */
.slider-card {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 13px 15px;
  border-radius: 10px;
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
}
.slider-card-low { background: var(--surface-low); }
.slider-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.slider-val { color: var(--primary); font-family: var(--font-mono); font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums; }
input[type="range"] { width: 100%; accent-color: var(--primary); cursor: pointer; }

/* Detail Tables & Metadata */
.export-table { width: 100%; border-collapse: collapse; text-align: left; }
.export-table th {
  padding: 8px 10px 8px 0;
  border-bottom: 1px solid var(--outline-variant);
  font-size: 12px;
  font-weight: 600;
  color: var(--on-surface-variant);
}
.export-table td {
  padding: 10px 10px 10px 0;
  border-bottom: 1px solid var(--surface-high);
  vertical-align: middle;
}
.export-table tr:last-child td { border-bottom: none; }
.text-right { text-align: right; padding-right: 0 !important; }

.meta-list { display: flex; flex-direction: column; gap: 8px; }
.meta-row { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.meta-path { max-width: 240px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.ipc-log {
  list-style: none;
  padding: 10px 12px;
  border-radius: 10px;
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  display: flex;
  flex-direction: column;
  gap: 5px;
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--on-surface);
  font-variant-numeric: tabular-nums;
}

/* Quick Toggle Popover Preview on Tray Screen */
.qt-popover-wrap { position: relative; z-index: 15; padding: 14px; display: flex; justify-content: flex-end; }
.qt-popover {
  width: 100%;
  max-width: 360px;
  border-radius: 20px;
  padding: 15px;
  display: flex;
  flex-direction: column;
  gap: 12px;
  background: rgba(248, 249, 250, 0.80);
  backdrop-filter: blur(28px);
  -webkit-backdrop-filter: blur(28px);
}
.qt-tile {
  padding: 9px 10px;
  border-radius: 10px;
  border: none;
  display: flex;
  align-items: center;
  gap: 8px;
  text-align: left;
  cursor: pointer;
  background: var(--surface-highest);
  color: var(--on-surface);
  transition: background-color 120ms ease-out, color 120ms ease-out;
}
.tahoe-glass-dark .qt-tile { background: var(--dark-surface-high); color: var(--dark-on-surface); }
.qt-tile[aria-pressed="true"] { background: var(--accent); color: var(--on-primary); }
.qt-tile[aria-pressed="true"] .qt-sub { color: rgba(255, 255, 255, 0.85); }
.qt-sub { font-size: 11px; color: var(--on-surface-variant); display: block; }
.tahoe-glass-dark .qt-sub { color: var(--dark-on-surface-variant); }
.qt-sliders {
  padding: 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.78);
  border: 1px solid var(--outline-variant);
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.tahoe-glass-dark .qt-sliders {
  background: rgba(29, 32, 33, 0.78);
  border-color: var(--dark-outline-variant);
}

.tray-icon-badge {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: var(--surface-highest);
  color: var(--on-surface);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.tray-icon-badge.primary { background: var(--primary); color: var(--on-primary); }

.icon-svg { width: 18px; height: 18px; display: inline-block; flex-shrink: 0; }
.icon-sm { width: 15px; height: 15px; }
.icon-lg { width: 22px; height: 22px; }
.text-primary { color: var(--primary); }
.text-secondary { color: var(--secondary); }
.row-between { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.row-gap-sm { display: flex; align-items: center; gap: 8px; }
.row-gap-xs { display: flex; align-items: center; gap: 5px; }
.divider-top { padding-top: 10px; border-top: 1px solid var(--surface-high); }
"##;
