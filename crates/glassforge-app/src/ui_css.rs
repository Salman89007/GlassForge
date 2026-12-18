pub const STUDIO_CSS: &str = r##"
:root {
  --primary: #00652C;
  --on-primary: #FFFFFF;
  --primary-container: #15803D;
  --secondary: #AC3400;
  --secondary-container: #FD6B36;
  --tertiary: #97344A;
  --error: #BA1A1A;
  --error-container: #FFDAD6;
  --on-error-container: #93000A;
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
  --inverse-surface: #2E3132;
  --inverse-on-surface: #F0F1F2;
  --dark-on-surface: #E1E3E4;
  --accent: #00652C;
  --accent-soft: #DAE6D7;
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
.btn-danger:hover { background: var(--error); color: #FFFFFF; }

.btn-sm { padding: 6px 12px; font-size: 12px; line-height: 16px; gap: 5px; }
.btn-xs { padding: 4px 10px; font-size: 12px; line-height: 14px; gap: 4px; border-radius: 8px; }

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
  box-shadow: 0 1px 2px rgba(0,0,0,0.22);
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

/* Accent Swatches */
.swatch-row { display: flex; align-items: center; gap: 10px; }
.accent-swatch {
  width: 24px;
  height: 24px;
  border-radius: 9999px;
  border: 2px solid transparent;
  cursor: pointer;
  transition: transform 120ms ease-out, box-shadow 120ms ease-out;
}
.accent-swatch.active { box-shadow: 0 0 0 2px #FFFFFF, 0 0 0 4px var(--swatch-color); transform: scale(1.06); }
.sw-emerald { background: #00652C; --swatch-color: #00652C; }
.sw-amber { background: #AC3400; --swatch-color: #AC3400; }
.sw-berry { background: #97344A; --swatch-color: #97344A; }
.sw-graphite { background: #2E3132; --swatch-color: #2E3132; }

/* Desktop Preview Stage */
.desktop-stage {
  position: relative;
  width: 100%;
  min-height: 416px;
  border-radius: 16px;
  overflow: hidden;
  border: 1px solid var(--outline-variant);
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}
.stage-tray { min-height: 495px; justify-content: flex-start; }

.stage-wallpaper { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; }

.preview-menubar {
  position: relative;
  z-index: 15;
  padding: 6px 14px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  color: var(--dark-on-surface);
  background: rgba(17, 20, 21, 0.70);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  transition: opacity 240ms cubic-bezier(0.2, 0, 0, 1);
}
.mb-left, .mb-right { display: flex; align-items: center; gap: 12px; font-size: 12.5px; }
.mb-right { gap: 9px; font-variant-numeric: tabular-nums; }
.mb-app { font-weight: 600; }

.stage-windows {
  position: relative;
  z-index: 10;
  flex: 1;
  padding: 18px;
  display: grid;
  grid-template-columns: 1.32fr 0.96fr;
  gap: 14px;
  align-items: center;
}

.tahoe-glass-surface {
  box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.55), 0 16px 40px -12px rgba(17, 20, 21, 0.30);
  border: 1px solid rgba(255, 255, 255, 0.45);
  color: var(--on-surface);
}
.tahoe-glass-dark {
  box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.22), 0 18px 42px -12px rgba(0, 0, 0, 0.55);
  border: 1px solid rgba(255, 255, 255, 0.18);
  color: var(--dark-on-surface);
}

.preview-window { overflow: hidden; display: flex; flex-direction: column; transition: all 220ms cubic-bezier(0.2, 0, 0, 1); }
.win-titlebar {
  padding: 8px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  border-bottom: 1px solid rgba(128, 138, 132, 0.24);
  font-size: 12px;
  font-weight: 600;
}
.traffic-lights { display: flex; align-items: center; gap: 5px; }
.tl {
  width: 13px;
  height: 13px;
  border-radius: 9999px;
  border: none;
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 9.5px;
  font-weight: 700;
  line-height: 1;
}
.tl-r { background: #BA1A1A; color: #FFFFFF; }
.tl-y { background: #FD6B36; color: #5D1900; cursor: pointer; transition: transform 120ms ease-out; }
.tl-y:hover { transform: scale(1.25); }
.tl-g { background: #15803D; color: #D3FFD5; cursor: pointer; transition: transform 120ms ease-out; }
.tl-g:hover { transform: scale(1.25); }
.col-span-full { grid-column: 1 / -1; }

.win-body { display: grid; grid-template-columns: 114px 1fr; min-height: 175px; }
.win-sidebar {
  padding: 9px 7px;
  border-right: 1px solid rgba(128, 138, 132, 0.22);
  background: rgba(255, 255, 255, 0.30);
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.tahoe-glass-dark .win-sidebar { background: rgba(255, 255, 255, 0.06); }
.sb-heading { font-size: 11px; font-weight: 600; opacity: 0.72; padding: 0 6px 2px; }
.sb-item { padding: 4px 6px; border-radius: 6px; display: flex; align-items: center; gap: 5px; font-size: 11.5px; }
.sb-item.active { background: rgba(255, 255, 255, 0.65); font-weight: 600; }
.tahoe-glass-dark .sb-item.active { background: rgba(255, 255, 255, 0.14); }

.win-content { padding: 12px; display: flex; flex-direction: column; gap: 9px; }
.crate-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
.crate-tile {
  padding: 8px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.62);
  border: 1px solid rgba(255, 255, 255, 0.36);
  display: flex;
  align-items: center;
  gap: 7px;
}
.tahoe-glass-dark .crate-tile { background: rgba(255, 255, 255, 0.09); border-color: rgba(255, 255, 255, 0.14); }
.crate-name { font-size: 11.5px; font-weight: 600; display: block; }
.crate-sub { font-family: var(--font-mono); font-size: 11px; opacity: 0.78; display: block; }

.term-body {
  padding: 12px;
  display: flex;
  flex-direction: column;
  gap: 5px;
  font-family: var(--font-mono);
  font-size: 11.5px;
  background: rgba(255, 255, 255, 0.45);
  min-height: 175px;
}
.tahoe-glass-dark .term-body { background: rgba(12, 15, 16, 0.42); }

/* Control Center / Quick Controls Popover */
.preview-cc { padding: 14px; display: flex; flex-direction: column; gap: 10px; transition: all 220ms cubic-bezier(0.2, 0, 0, 1); }
.cc-tiles { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
.cc-tile { padding: 8px; border-radius: 10px; background: rgba(255, 255, 255, 0.68); display: flex; align-items: center; gap: 6px; font-size: 12px; font-weight: 600; }
.tahoe-glass-dark .cc-tile, .tahoe-glass-dark .cc-meter { background: rgba(255, 255, 255, 0.10); }
.cc-meter { padding: 9px; border-radius: 10px; background: rgba(255, 255, 255, 0.68); display: flex; flex-direction: column; gap: 6px; }
.meter-track { height: 7px; width: 100%; border-radius: 9999px; background: rgba(120, 130, 125, 0.28); overflow: hidden; }
.meter-fill { height: 100%; border-radius: 9999px; background: var(--accent); transition: width 120ms ease-out; }

/* Preview Classic macOS Dock */
.dock-wrap-bottom { position: relative; z-index: 20; padding-bottom: 10px; display: flex; justify-content: center; }
.dock-wrap-left { position: absolute; left: 10px; top: 44px; bottom: 10px; z-index: 20; display: flex; align-items: center; }
.dock-wrap-right { position: absolute; right: 10px; top: 44px; bottom: 10px; z-index: 20; display: flex; align-items: center; }

.preview-dock {
  padding: 6px 10px;
  border-radius: 18px;
  display: flex;
  flex-direction: row;
  align-items: flex-end;
  gap: 7px;
  transition: opacity 240ms cubic-bezier(0.2, 0, 0, 1), transform 240ms cubic-bezier(0.2, 0, 0, 1), background-color 200ms ease;
}
.preview-dock.vertical { flex-direction: column; align-items: center; padding: 10px 6px; gap: 5px; }

.dock-slot-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  background: transparent;
  border: none;
  cursor: pointer;
  padding: 0;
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
  color: #FFFFFF;
  transition: transform 150ms cubic-bezier(0.2, 0.8, 0.2, 1), width 150ms ease, height 150ms ease;
}
.d-finder { background: linear-gradient(180deg, #38BDF8 0%, #2563EB 100%); }
.d-safari { background: linear-gradient(180deg, #22D3EE 0%, #3B82F6 100%); }
.d-term { background: #2E3132; color: #F0F1F2; }
.d-notes { background: linear-gradient(180deg, #FCD34D 0%, #F59E0B 100%); color: #191C1D; }
.d-settings { background: linear-gradient(180deg, #A1A1AA 0%, #52525B 100%); }
.d-glassforge { background: var(--accent); color: #FFFFFF; }
.d-trash { background: rgba(225, 227, 228, 0.92); color: #191C1D; border-color: var(--outline-variant); }

.classic-dock-icon.clear-style {
  background: rgba(255, 255, 255, 0.42) !important;
  color: #191C1D !important;
}
.tahoe-glass-dark .classic-dock-icon.clear-style {
  background: rgba(255, 255, 255, 0.16) !important;
  color: #E1E3E4 !important;
}
.classic-dock-icon.d-glassforge {
  background: var(--accent) !important;
  color: #FFFFFF !important;
}

.dock-dot { width: 4px; height: 4px; border-radius: 9999px; background: var(--on-surface); }
.dock-dot.off { background: transparent; }
.dock-sep-v { width: 1px; height: 30px; margin-bottom: 5px; background: rgba(25, 28, 29, 0.25); }
.dock-sep-h { height: 1px; width: 28px; margin: 3px 0; background: rgba(25, 28, 29, 0.25); }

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
.qt-tile[aria-pressed="true"] { background: var(--accent); color: #FFFFFF; }
.qt-tile[aria-pressed="true"] .qt-sub { color: rgba(255, 255, 255, 0.85); }
.qt-sub { font-size: 11px; color: var(--on-surface-variant); display: block; }
.qt-sliders {
  padding: 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.78);
  border: 1px solid var(--outline-variant);
  display: flex;
  flex-direction: column;
  gap: 8px;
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
.tray-icon-badge.primary { background: var(--primary); color: #FFFFFF; }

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
