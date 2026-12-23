pub const STUDIO_CSS: &str = r##"
:root {
  /* macOS Tahoe 26 Liquid Glass Studio Palette */
  --primary: #007AFF;
  --on-primary: #FFFFFF;
  --primary-container: #0062CC;
  --on-primary-container: #DCEEFF;
  --secondary: #FF7A00;
  --on-secondary: #FFFFFF;
  --secondary-container: #FEBC2E;
  --on-secondary-container: #5C3900;
  --tertiary: #AF52DE;
  --on-tertiary: #FFFFFF;
  --error: #FF3B30;
  --on-error: #FFFFFF;
  --error-container: #FFE5E3;
  --on-error-container: #9E120B;
  --background: #F5F7FA;
  --on-background: #14181F;
  --surface: #F5F7FA;
  --surface-dim: #DDE2EA;
  --surface-bright: #FFFFFF;
  --surface-lowest: #FFFFFF;
  --surface-low: #F0F3F8;
  --surface-container: #E7ECF4;
  --surface-high: #E0E6F0;
  --surface-highest: #D5DDE9;
  --on-surface: #14181F;
  --surface-variant: #E4F0FF;
  --on-surface-variant: #485364;
  --outline: #7D899C;
  --outline-variant: #CCD5E2;
  --inverse-surface: #1E222A;
  --inverse-on-surface: #F2F5FA;

  /* Dark Liquid Glass Tokens */
  --dark-primary: #409CFF;
  --dark-on-primary: #001D3D;
  --dark-secondary: #FFB340;
  --dark-tertiary: #DA8FFF;
  --dark-error: #FF6961;
  --dark-surface: #12161C;
  --dark-surface-lowest: #0B0E13;
  --dark-surface-low: #181D25;
  --dark-surface-container: #1E242E;
  --dark-surface-high: #28303D;
  --dark-surface-highest: #343E4F;
  --dark-on-surface: #F2F6FC;
  --dark-surface-variant: #253449;
  --dark-on-surface-variant: #B5C2D4;
  --dark-outline: #6E7E94;
  --dark-outline-variant: #313C4E;

  /* Dynamic Active Accent (synced live with macOS Tahoe 26 Accent Swatches) */
  --accent: #007AFF;
  --accent-rgb: 0, 122, 255;
  --accent-dark: #409CFF;
  --accent-soft: #E4F0FF;

  /* Spring & Typography Tokens */
  --spring: cubic-bezier(0.22, 1, 0.36, 1);
  --font-display: -apple-system, BlinkMacSystemFont, "SF Pro Display", "Segoe UI Variable Display", "Segoe UI", sans-serif;
  --font-body: -apple-system, BlinkMacSystemFont, "SF Pro Text", "Segoe UI Variable Text", "Segoe UI", sans-serif;
  --font-mono: "SF Mono", "Cascadia Code", "Fira Code", "Consolas", monospace;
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

.view-page { display: none; min-height: 100vh; flex-direction: column; background: var(--surface); animation: viewFade 180ms var(--spring); }
.view-page.active { display: flex; }
.hidden { display: none !important; }

@keyframes viewFade {
  from { opacity: 0.72; transform: translateY(4px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes glassPopIn {
  from { opacity: 0; transform: translateY(-6px) scale(0.95); }
  to { opacity: 1; transform: translateY(0) scale(1); }
}

@keyframes dockBounce {
  0%, 100% { transform: translateY(0); }
  25% { transform: translateY(-16px); }
  45% { transform: translateY(0); }
  65% { transform: translateY(-9px); }
  82% { transform: translateY(0); }
  92% { transform: translateY(-3px); }
}

/* Header */
.studio-header {
  background: rgba(255, 255, 255, 0.88);
  backdrop-filter: blur(22px);
  -webkit-backdrop-filter: blur(22px);
  border-bottom: 1px solid var(--outline-variant);
  padding: 8px 20px;
  position: sticky;
  top: 0;
  z-index: 40;
}

.header-inner {
  max-width: 1360px;
  margin: 0 auto;
  display: flex;
  flex-wrap: nowrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.brand-group { display: flex; align-items: center; gap: 10px; min-width: 0; overflow: hidden; }

.brand-icon {
  width: 36px;
  height: 36px;
  border-radius: 10px;
  background: linear-gradient(180deg, var(--accent) 0%, var(--primary-container) 100%);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.45), 0 4px 12px rgba(var(--accent-rgb), 0.28);
  color: var(--on-primary);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.brand-text { display: flex; flex-direction: column; gap: 1px; min-width: 0; }
.brand-title-row { display: flex; flex-wrap: nowrap; align-items: center; gap: 7px; }

.brand-title {
  font-family: var(--font-display);
  font-size: 16.5px;
  line-height: 20px;
  letter-spacing: -0.25px;
  font-weight: 700;
  color: var(--on-surface);
  white-space: nowrap;
}

.env-pill {
  padding: 2px 8px;
  border-radius: 9999px;
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  font-family: var(--font-mono);
  font-size: 11px;
  line-height: 14px;
  font-weight: 500;
  color: var(--on-surface-variant);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.brand-subtitle { font-size: 11.5px; line-height: 15px; color: var(--on-surface-variant); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
.header-actions { display: flex; flex-wrap: nowrap; align-items: center; gap: 6px; flex-shrink: 0; }

@media (max-width: 1080px) {
  .header-inner { flex-wrap: wrap; }
  .header-actions { flex-wrap: wrap; }
}

.status-badge {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  padding: 5px 10px;
  border-radius: 9999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 11.5px;
  line-height: 14px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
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
  gap: 5px;
  padding: 5px 10px;
  border-radius: 9999px;
  font-family: var(--font-body);
  font-size: 12px;
  line-height: 15px;
  font-weight: 600;
  white-space: nowrap;
  cursor: pointer;
  text-decoration: none;
  transition: background-color 140ms var(--spring), border-color 140ms var(--spring), color 140ms var(--spring), transform 140ms var(--spring), box-shadow 140ms var(--spring);
}
.btn:active { transform: scale(0.97); }
.btn-full { width: 100%; border-radius: 12px; }

.btn-secondary {
  background: var(--surface-lowest);
  color: var(--on-surface);
  border: 1px solid var(--outline-variant);
}
.btn-secondary:hover { background: var(--surface-low); border-color: var(--accent); }

.btn-soft {
  background: var(--surface-low);
  color: var(--on-surface);
  border: 1px solid var(--outline-variant);
}
.btn-soft:hover { background: var(--surface-container); }

.btn-primary {
  background: var(--accent);
  color: var(--on-primary);
  border: 1px solid transparent;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.32), 0 3px 10px rgba(var(--accent-rgb), 0.28);
}
.btn-primary:hover { filter: brightness(1.07); transform: translateY(-0.5px); }

.btn-danger {
  background: var(--error-container);
  color: var(--on-error-container);
  border: 1px solid transparent;
}
.btn-danger:hover { background: var(--error); color: var(--on-error); }

.btn-sm { padding: 6px 12px; font-size: 12px; line-height: 15px; gap: 5px; }
.btn-xs { padding: 4px 10px; font-size: 11.5px; line-height: 14px; gap: 4px; }

/* Main Containers */
.workbench { flex: 1; padding: 12px 16px 24px; overflow-x: hidden; }
.container-xl { max-width: 1360px; width: 100%; margin: 0 auto; }

.workbench-grid {
  display: grid;
  grid-template-columns: 300px minmax(0, 1fr);
  gap: 14px;
  align-items: start;
}
.detail-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.35fr) minmax(0, 1fr);
  gap: 18px;
  align-items: start;
}
.tray-grid {
  display: grid;
  grid-template-columns: minmax(0, 1.04fr) minmax(0, 1fr);
  gap: 18px;
  align-items: start;
}
.metrics-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 14px;
}
.grid-2 { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
.grid-3 { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px; }

@media (max-width: 1020px) {
  .workbench-grid, .detail-grid, .tray-grid { grid-template-columns: 1fr; }
  .metrics-grid { grid-template-columns: repeat(2, 1fr); }
}

.col-stack { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
.section-stack { display: flex; flex-direction: column; gap: 8px; }

/* Cards */
.card {
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
  border-radius: 18px;
  padding: 16px 18px;
  box-shadow: 0 2px 8px rgba(15, 23, 42, 0.04);
  display: flex;
  flex-direction: column;
  gap: 13px;
}
.card-compact { padding: 14px 16px; gap: 11px; }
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

.headline-md { font-family: var(--font-display); font-size: 16.5px; line-height: 22px; font-weight: 700; color: var(--on-surface); letter-spacing: -0.15px; }
.title-md { font-family: var(--font-display); font-size: 14.5px; line-height: 19px; font-weight: 600; color: var(--on-surface); }
.label-lg { font-size: 13.5px; line-height: 18px; font-weight: 600; color: var(--on-surface); }
.label-md { font-size: 12.5px; line-height: 16px; font-weight: 600; color: var(--on-surface); }
.label-sm { font-size: 11.5px; line-height: 14px; font-weight: 500; color: var(--on-surface-variant); }
.body-sm { font-size: 12.5px; line-height: 17px; color: var(--on-surface-variant); }
.mono-sm { font-family: var(--font-mono); font-size: 11.5px; line-height: 15px; font-weight: 500; font-variant-numeric: tabular-nums; }
.truncate { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }

.arch-badge {
  padding: 3px 9px;
  border-radius: 9999px;
  background: var(--surface-low);
  font-family: var(--font-mono);
  font-size: 11.5px;
  color: var(--on-surface-variant);
  white-space: nowrap;
  flex-shrink: 0;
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
.select-input:focus { outline: 2px solid var(--accent); outline-offset: 1px; }

.service-box, .dll-row {
  padding: 9px 11px;
  border-radius: 12px;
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
  transition: border-color 140ms var(--spring), background-color 140ms var(--spring), transform 140ms var(--spring);
}
.dll-link:hover { border-color: var(--accent); background: var(--surface-lowest); transform: translateY(-1px); }
.dll-meta { display: flex; flex-direction: column; gap: 2px; min-width: 0; }

.dll-chip {
  padding: 3px 9px;
  border-radius: 9999px;
  background: var(--accent-soft);
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.dll-chip.ejected, .dll-chip.missing { background: var(--error-container); color: var(--on-error-container); }
.dll-chip.muted { background: var(--surface-high); color: var(--on-surface-variant); }

/* Tahoe 26 Pill Switches */
.toggle-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 11px 14px;
  border-radius: 12px;
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
  cursor: pointer;
  transition: border-color 140ms var(--spring);
}
.toggle-row:hover { border-color: var(--accent); }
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
  transition: background-color 180ms var(--spring);
}
.switch-btn[aria-checked="true"] { background: var(--accent); }
.switch-thumb {
  pointer-events: none;
  display: inline-block;
  height: 20px;
  width: 20px;
  border-radius: 9999px;
  background: #FFFFFF;
  box-shadow: 0 1px 3px rgba(15, 23, 42, 0.25);
  transform: translateX(0px);
  transition: transform 200ms var(--spring);
}
.switch-btn[aria-checked="true"] .switch-thumb { transform: translateX(20px); }

.switch-sm { height: 20px; width: 36px; }
.switch-sm .switch-thumb { height: 16px; width: 16px; }
.switch-sm[aria-checked="true"] .switch-thumb { transform: translateX(16px); }

/* Presets */
.preset-card {
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
  border-radius: 16px;
  padding: 13px 15px;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  gap: 4px;
  transition: background-color 160ms var(--spring), border-color 160ms var(--spring), transform 160ms var(--spring), box-shadow 160ms var(--spring);
}
.preset-card:hover { border-color: var(--accent); transform: translateY(-1px); }
.preset-card.active {
  background: var(--surface-lowest);
  border: 2px solid var(--accent);
  padding: 12px 14px;
  box-shadow: 0 4px 14px rgba(var(--accent-rgb), 0.14);
}
.preset-badge { font-size: 11.5px; font-weight: 600; color: var(--on-surface-variant); }
.preset-card.active .preset-badge { color: var(--accent); }

/* Segmented Pills */
.seg-group {
  display: inline-flex;
  padding: 3px;
  border-radius: 9999px;
  background: var(--surface-low);
  border: 1px solid var(--outline-variant);
  gap: 2px;
}
.seg-btn {
  border: none;
  background: transparent;
  padding: 4px 10px;
  border-radius: 9999px;
  font-family: var(--font-body);
  font-size: 11.5px;
  font-weight: 600;
  color: var(--on-surface-variant);
  cursor: pointer;
  transition: background-color 160ms var(--spring), color 160ms var(--spring);
}
.seg-btn:hover { color: var(--on-surface); }
.seg-btn.active { background: var(--accent); color: var(--on-primary); box-shadow: 0 1px 4px rgba(var(--accent-rgb), 0.28); }
.seg-group-stretch { display: flex; width: 100%; }
.seg-group-stretch .seg-btn { flex: 1; padding: 4px 6px; }

/* macOS Tahoe 26 Accent Swatches (`frame_15_236.7s.png`) */
.swatch-row { display: flex; align-items: center; gap: 8px; }
.accent-swatch {
  width: 22px;
  height: 22px;
  border-radius: 9999px;
  border: 2px solid rgba(255, 255, 255, 0.8);
  cursor: pointer;
  transition: transform 150ms var(--spring), box-shadow 150ms var(--spring);
}
.accent-swatch:hover { transform: scale(1.1); }
.accent-swatch.active { box-shadow: 0 0 0 2px var(--surface-bright), 0 0 0 4px var(--swatch-color); transform: scale(1.08); }
.sw-blue { background: #007AFF; --swatch-color: #007AFF; }
.sw-emerald { background: #007D3E; --swatch-color: #007D3E; }
.sw-purple { background: #AF52DE; --swatch-color: #AF52DE; }
.sw-pink { background: #FF2D55; --swatch-color: #FF2D55; }
.sw-amber { background: #FF7A00; --swatch-color: #FF7A00; }
.sw-graphite { background: #636366; --swatch-color: #636366; }

/* macOS Tahoe 26 Icon & Widget Style 4-Tile Picker (`frame_15_236.7s.png`) */
.icon-style-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
.icon-style-btn {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 7px 4px;
  border-radius: 12px;
  border: 1px solid var(--outline-variant);
  background: var(--surface-low);
  cursor: pointer;
  font-size: 11px;
  font-weight: 600;
  color: var(--on-surface-variant);
  transition: border-color 150ms var(--spring), transform 150ms var(--spring), background-color 150ms var(--spring);
}
.icon-style-btn:hover { border-color: var(--accent); transform: translateY(-1px); }
.icon-style-btn.active { border: 2px solid var(--accent); background: var(--surface-lowest); color: var(--accent); padding: 6px 3px; }
.is-preview {
  width: 30px;
  height: 30px;
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 13px;
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.45), 0 2px 5px rgba(0,0,0,0.16);
}
.is-default { background: linear-gradient(180deg, #38BDF8 0%, #007AFF 100%); color: #FFF; }
.is-dark { background: linear-gradient(180deg, #272B33 0%, #14171D 100%); color: #409CFF; border: 1px solid rgba(255,255,255,0.15); }
.is-clear { background: linear-gradient(180deg, rgba(255,255,255,0.55) 0%, rgba(210,232,255,0.32) 100%); color: #1E3A5F; border: 1px solid rgba(255,255,255,0.85); }
.is-tinted { background: linear-gradient(180deg, rgba(var(--accent-rgb), 0.72) 0%, rgba(var(--accent-rgb), 0.95) 100%); color: #E8F4FF; }

/* ============================================================================
   LIVE macOS TAHOE 26 DESKTOP PREVIEW STAGE
   ============================================================================ */
.desktop-stage {
  position: relative;
  width: 100%;
  height: 388px;
  border-radius: 18px;
  overflow: hidden;
  border: 1px solid var(--outline-variant);
  box-shadow: 0 12px 32px -12px rgba(10, 28, 64, 0.24);
  display: flex;
  flex-direction: column;
  justify-content: space-between;
}
.stage-tray { height: auto; min-height: 520px; justify-content: flex-start; }

.stage-wallpaper { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; transition: opacity 260ms ease; }

/* Authentic macOS Tahoe 26 Completely Transparent Borderless Menu Bar (`frame_01..28`) */
.preview-menubar {
  position: relative;
  z-index: 22;
  height: 28px;
  padding: 0 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  color: #FFFFFF;
  text-shadow: 0 1px 2px rgba(0, 14, 40, 0.45);
  background: linear-gradient(180deg, rgba(4, 14, 34, 0.22) 0%, rgba(4, 14, 34, 0.02) 100%);
  transition: opacity 220ms var(--spring), background 220ms var(--spring);
  flex-shrink: 0;
}
.preview-menubar.frosted {
  background: rgba(246, 248, 253, 0.68);
  color: #14161B;
  text-shadow: none;
  backdrop-filter: blur(22px) saturate(1.35);
  -webkit-backdrop-filter: blur(22px) saturate(1.35);
  border-bottom: 1px solid rgba(0, 0, 0, 0.08);
}
.preview-menubar.frosted-dark {
  background: rgba(20, 24, 32, 0.72);
  color: #F4F7FC;
  text-shadow: none;
  backdrop-filter: blur(22px) saturate(1.35);
  -webkit-backdrop-filter: blur(22px) saturate(1.35);
  border-bottom: 1px solid rgba(255, 255, 255, 0.14);
}
.mb-siri-orb {
  width: 13px;
  height: 13px;
  border-radius: 9999px;
  background: radial-gradient(circle at 32% 30%, #67E8F9 0%, #3B82F6 44%, #C026D3 78%, #FB7185 100%);
  box-shadow: inset 0 1px 1.5px rgba(255,255,255,0.75), 0 1px 3px rgba(0,0,0,0.22);
  display: inline-block;
}
.mb-bat-pill {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  font-size: 11px;
  font-weight: 600;
}
.mb-bat-shell {
  width: 19px;
  height: 10px;
  border-radius: 2.5px;
  border: 1.2px solid currentColor;
  padding: 1.2px;
  position: relative;
  display: inline-flex;
  align-items: center;
}
.mb-bat-shell::after {
  content: "";
  position: absolute;
  right: -2.8px;
  width: 1.6px;
  height: 4px;
  border-radius: 0 1px 1px 0;
  background: currentColor;
}
.mb-bat-fill { width: 100%; height: 100%; border-radius: 1px; background: currentColor; }

/* Authentic macOS Sequoia Control Center (`01:06`, `04:50`) */
.macos-cc-panel {
  position: absolute;
  top: 30px;
  right: 10px;
  z-index: 35;
  width: 266px;
  padding: 9px;
  border-radius: 18px;
  background: rgba(244, 247, 252, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.72);
  box-shadow: inset 0 1px 0 #FFFFFF, 0 18px 40px -10px rgba(8, 22, 48, 0.38);
  backdrop-filter: blur(28px) saturate(1.45);
  -webkit-backdrop-filter: blur(28px) saturate(1.45);
  color: #14161B;
  display: flex;
  flex-direction: column;
  gap: 7px;
  animation: glassPopIn 170ms var(--spring);
}
.macos-cc-panel.dark-mode {
  background: rgba(28, 32, 40, 0.84);
  border-color: rgba(255, 255, 255, 0.16);
  color: #F4F7FC;
  box-shadow: inset 0 1px 0 rgba(255,255,255,0.14), 0 18px 40px -10px rgba(0, 0, 0, 0.56);
}
.mcc-card {
  background: rgba(255, 255, 255, 0.66);
  border: 1px solid rgba(255, 255, 255, 0.72);
  border-radius: 12px;
  padding: 7px 8px;
  box-shadow: 0 2px 6px rgba(10, 20, 40, 0.06);
  display: flex;
  flex-direction: column;
  gap: 5px;
}
.macos-cc-panel.dark-mode .mcc-card {
  background: rgba(255, 255, 255, 0.10);
  border-color: rgba(255, 255, 255, 0.12);
}
.mcc-row {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 2px 3px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  text-align: left;
  transition: background-color 120ms ease;
}
.mcc-row:hover { background: rgba(0, 0, 0, 0.06); }
.mcc-badge {
  width: 24px;
  height: 24px;
  border-radius: 9999px;
  background: var(--accent);
  color: #FFFFFF;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.mcc-badge.off { background: rgba(120, 130, 145, 0.25); color: inherit; }
.mcc-badge.purple { background: #5856D6; color: #FFFFFF; }
.mcc-sq-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; flex: 1; }
.mcc-sq-btn {
  border-radius: 12px;
  border: 1px solid rgba(255, 255, 255, 0.72);
  background: rgba(255, 255, 255, 0.66);
  color: inherit;
  padding: 6px 4px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  font-size: 9.5px;
  font-weight: 600;
  line-height: 11px;
  text-align: center;
  cursor: pointer;
  transition: background-color 140ms ease, color 140ms ease;
}
.macos-cc-panel.dark-mode .mcc-sq-btn { background: rgba(255,255,255,0.10); border-color: rgba(255,255,255,0.12); }
.mcc-sq-btn.active { background: var(--accent); color: #FFFFFF; border-color: transparent; }
.mcc-pill-slider {
  -webkit-appearance: none;
  appearance: none;
  width: 100%;
  height: 18px;
  border-radius: 9999px;
  background: rgba(0, 0, 0, 0.10);
  border: 1px solid rgba(0, 0, 0, 0.08);
  outline: none;
  cursor: pointer;
}
.mcc-pill-slider::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 18px;
  height: 18px;
  border-radius: 9999px;
  background: #FFFFFF;
  box-shadow: 0 1px 4px rgba(0,0,0,0.28);
  cursor: pointer;
}

/* Preview Notification Center & Widgets Sidebar (`01:40`, `01:44`) */
.preview-nc-drawer {
  position: absolute;
  top: 30px;
  right: 8px;
  bottom: 58px;
  z-index: 36;
  width: 222px;
  display: flex;
  flex-direction: column;
  gap: 7px;
  animation: glassPopIn 180ms var(--spring);
  pointer-events: auto;
}
.nc-card {
  border-radius: 15px;
  padding: 9px 10px;
  background: rgba(246, 249, 255, 0.80);
  border: 1px solid rgba(255, 255, 255, 0.78);
  box-shadow: 0 10px 24px -8px rgba(8, 20, 44, 0.30);
  backdrop-filter: blur(22px);
  color: #14161B;
}
.nc-weather {
  background: linear-gradient(180deg, rgba(46, 112, 192, 0.90) 0%, rgba(92, 146, 206, 0.88) 100%);
  color: #FFFFFF;
  border-color: rgba(255, 255, 255, 0.42);
}
.nc-rings { display: grid; grid-template-columns: repeat(4, 1fr); gap: 6px; margin-top: 6px; text-align: center; }
.nc-ring {
  width: 34px;
  height: 34px;
  border-radius: 9999px;
  margin: 0 auto 2px;
  border: 3.5px solid #30D158;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 11px;
  font-weight: 700;
}

/* Preview Full-Stage Launchpad (`01:56`, `02:00`) */
.preview-launchpad {
  position: absolute;
  inset: 0;
  z-index: 39;
  background: rgba(10, 18, 36, 0.42);
  backdrop-filter: blur(26px) saturate(1.3);
  -webkit-backdrop-filter: blur(26px) saturate(1.3);
  padding: 22px 26px 18px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  animation: glassPopIn 180ms var(--spring);
}
.lp-search {
  width: 190px;
  height: 26px;
  border-radius: 9999px;
  border: 1px solid rgba(255, 255, 255, 0.52);
  background: rgba(255, 255, 255, 0.20);
  padding: 0 12px;
  color: #FFFFFF;
  font-size: 11.5px;
  outline: none;
}
.lp-search::placeholder { color: rgba(255, 255, 255, 0.72); }
.lp-grid {
  width: 100%;
  max-width: 520px;
  display: grid;
  grid-template-columns: repeat(6, 1fr);
  gap: 14px 10px;
}
.lp-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  background: transparent;
  border: none;
  color: #FFFFFF;
  text-shadow: 0 1px 3px rgba(0,0,0,0.55);
  font-size: 10px;
  font-weight: 600;
  cursor: pointer;
  transition: transform 140ms var(--spring);
}
.lp-tile:hover { transform: scale(1.10); }

/* Preview Downloads Curved Fan Stack (`02:04`, `02:16`) */
.preview-fan-stack {
  position: absolute;
  bottom: 66px;
  right: 122px;
  z-index: 37;
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-items: flex-end;
  animation: glassPopIn 160ms var(--spring);
}
.fan-row {
  display: flex;
  align-items: center;
  gap: 7px;
  cursor: pointer;
  transition: transform 140ms var(--spring);
}
.fan-row:nth-child(1) { transform: translateX(-22px); }
.fan-row:nth-child(2) { transform: translateX(-13px); }
.fan-row:nth-child(3) { transform: translateX(-6px); }
.fan-row:nth-child(4) { transform: translateX(-1px); }
.fan-row:hover { filter: brightness(1.08); }
.fan-pill {
  padding: 3px 10px;
  border-radius: 9999px;
  background: rgba(20, 24, 34, 0.76);
  color: #FFFFFF;
  border: 1px solid rgba(255, 255, 255, 0.34);
  font-size: 10.5px;
  font-weight: 600;
  white-space: nowrap;
}
.fan-thumb {
  width: 30px;
  height: 30px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.94);
  color: #007AFF;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 12px;
  font-weight: 700;
  box-shadow: 0 4px 10px rgba(0, 0, 0, 0.28);
}

/* Preview Stage Manager Left Strip (`04:55`, `05:04`) */
.preview-stage-strip {
  position: absolute;
  left: 8px;
  top: 40px;
  bottom: 66px;
  z-index: 16;
  width: 68px;
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 8px;
}
.sm-thumb {
  height: 46px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.74);
  border: 1px solid rgba(255, 255, 255, 0.84);
  box-shadow: 0 6px 14px rgba(0, 0, 0, 0.24);
  backdrop-filter: blur(12px);
  padding: 5px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  font-size: 8.5px;
  font-weight: 700;
  color: #14161B;
  cursor: pointer;
  transform: perspective(260px) rotateY(14deg);
  transition: transform 150ms var(--spring);
}
.sm-thumb:hover { transform: perspective(260px) rotateY(0deg) translateX(4px) scale(1.06); }

/* Authentic Launchpad & Downloads Dock Icon Gradients */
.d-launchpad {
  background: linear-gradient(180deg, #F5F7FA 0%, #CFD6E0 100%);
  padding: 5px;
}
.lp-mini-3x3 {
  width: 100%;
  height: 100%;
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 2.5px;
}
.lp-mini-3x3 span { border-radius: 3px; }
.d-downloads { background: linear-gradient(180deg, #74D0FF 0%, #2496F3 100%); color: #FFFFFF; }
.mb-left, .mb-right { display: flex; align-items: center; gap: 3px; font-size: 12px; min-width: 0; }
.mb-right { gap: 4px; font-variant-numeric: tabular-nums; flex-shrink: 0; white-space: nowrap; }
.mb-item, .mb-icon-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 2px 7px;
  height: 22px;
  border-radius: 9999px;
  border: 1px solid transparent;
  background: transparent;
  color: inherit;
  font-size: 12px;
  font-weight: 500;
  white-space: nowrap;
  flex-shrink: 0;
  cursor: pointer;
  text-shadow: inherit;
  transition: background-color 140ms var(--spring), border-color 140ms var(--spring);
}
.mb-icon-btn { padding: 2px 6px; }
.mb-item.mb-app { font-weight: 700; }
.mb-item:hover, .mb-icon-btn:hover, .mb-item.open, .mb-icon-btn.open {
  background: rgba(255, 255, 255, 0.24);
  border-color: rgba(255, 255, 255, 0.48);
  backdrop-filter: blur(12px);
}

/* Authentic Liquid Glass Apple/Tahoe Menu (`b_433.0s.png`) & Wi-Fi Popover (`t_399.0s.png`) */
.tahoe-float-menu {
  position: absolute;
  top: 32px;
  left: 10px;
  z-index: 36;
  width: 214px;
  padding: 6px;
  border-radius: 16px;
  display: flex;
  flex-direction: column;
  gap: 1px;
  animation: glassPopIn 160ms var(--spring);
  backdrop-filter: blur(28px) saturate(1.35);
  -webkit-backdrop-filter: blur(28px) saturate(1.35);
}
.tahoe-wifi-popover {
  position: absolute;
  top: 32px;
  right: 94px;
  z-index: 36;
  width: 236px;
  padding: 12px;
  border-radius: 20px;
  display: flex;
  flex-direction: column;
  gap: 8px;
  animation: glassPopIn 160ms var(--spring);
  backdrop-filter: blur(28px) saturate(1.35);
  -webkit-backdrop-filter: blur(28px) saturate(1.35);
}
.tmenu-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 5px 9px;
  border-radius: 8px;
  border: none;
  background: transparent;
  color: inherit;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  text-align: left;
  transition: background-color 110ms ease, color 110ms ease;
}
.tmenu-row:hover { background: var(--accent); color: #FFFFFF; }
.tmenu-row:hover .tmenu-sc { color: rgba(255, 255, 255, 0.82); }
.tmenu-sc { font-size: 10.5px; opacity: 0.65; font-family: var(--font-mono); }
.tmenu-sep { height: 1px; margin: 4px 8px; background: rgba(120, 140, 165, 0.28); }

/* ============================================================================
   AUTHENTIC macOS TAHOE 26 MODULAR FLOATING CONTROL CENTER (`frame_25_389.3s.png`)
   ZERO OUTER CONTAINER BOX — Independent floating Liquid Glass capsules & orbs!
   ============================================================================ */
.tahoe-cc-floating {
  position: absolute;
  top: 30px;
  right: 10px;
  z-index: 35;
  width: 256px;
  display: flex;
  flex-direction: column;
  gap: 6px;
  animation: glassPopIn 180ms var(--spring);
}
.tahoe-cc-top-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
.tahoe-cc-left-col { display: flex; flex-direction: column; gap: 6px; }
.tahoe-cc-orb-pair { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; justify-items: center; }

.cc-glass-module {
  background: linear-gradient(155deg, rgba(22, 46, 86, 0.28) 0%, rgba(16, 36, 72, 0.18) 52%, rgba(255, 255, 255, 0.20) 100%);
  border: 1px solid rgba(255, 255, 255, 0.58);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.72), 0 8px 22px -6px rgba(4, 18, 48, 0.36);
  backdrop-filter: blur(24px) saturate(1.45);
  -webkit-backdrop-filter: blur(24px) saturate(1.45);
  color: #FFFFFF;
  text-shadow: 0 1px 3px rgba(0, 12, 34, 0.45);
  transition: transform 150ms var(--spring), background 150ms var(--spring);
}
.cc-glass-module:hover { transform: scale(1.02); }
.cc-glass-module.active-tint {
  background: linear-gradient(155deg, rgba(var(--accent-rgb), 0.56) 0%, rgba(var(--accent-rgb), 0.34) 100%);
  border-color: rgba(255, 255, 255, 0.72);
}

.cc-pill-btn {
  width: 100%;
  height: 38px;
  padding: 4px 9px 4px 5px;
  border-radius: 9999px;
  display: flex;
  align-items: center;
  gap: 7px;
  cursor: pointer;
  text-align: left;
}
.cc-badge-circle {
  width: 27px;
  height: 27px;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.24);
  color: #FFFFFF;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}
.cc-pill-btn.active-tint .cc-badge-circle { background: #FFFFFF; color: var(--accent); text-shadow: none; }

.cc-orb-btn {
  width: 38px;
  height: 38px;
  border-radius: 9999px;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}
.cc-orb-btn.white-active {
  background: rgba(255, 255, 255, 0.94);
  color: var(--accent);
  text-shadow: none;
  border-color: #FFFFFF;
}

.cc-now-card {
  border-radius: 18px;
  padding: 8px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 4px;
  min-height: 82px;
}
.cc-now-art {
  width: 28px;
  height: 28px;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.26);
  display: flex;
  align-items: center;
  justify-content: center;
}
.cc-now-controls { display: flex; align-items: center; justify-content: space-between; gap: 4px; }
.cc-mini-ctrl {
  flex: 1;
  border: none;
  border-radius: 8px;
  background: rgba(255, 255, 255, 0.16);
  color: #FFFFFF;
  font-size: 10.5px;
  padding: 3px 0;
  cursor: pointer;
}
.cc-mini-ctrl:hover { background: rgba(255, 255, 255, 0.32); }

.cc-slider-capsule {
  border-radius: 16px;
  padding: 6px 11px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.tahoe-range {
  -webkit-appearance: none;
  appearance: none;
  width: 100%;
  height: 6px;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.30);
  outline: none;
  cursor: pointer;
}
.tahoe-range::-webkit-slider-thumb {
  -webkit-appearance: none;
  appearance: none;
  width: 22px;
  height: 13px;
  border-radius: 9999px;
  background: #FFFFFF;
  box-shadow: 0 2px 6px rgba(0, 12, 34, 0.35);
  cursor: pointer;
}

.cc-bottom-orbs { display: flex; align-items: center; justify-content: space-between; }
.cc-edit-pill {
  align-self: center;
  padding: 4px 14px;
  border-radius: 9999px;
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
}

/* ============================================================================
   AUTHENTIC macOS TAHOE 26 SPOTLIGHT + 4 CIRCULAR ORBS (`t_395.0s` & `frame_02`)
   ============================================================================ */
.tahoe-spotlight-overlay {
  position: absolute;
  top: 56px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 38;
  width: min(86%, 456px);
  display: flex;
  flex-direction: column;
  gap: 8px;
  animation: glassPopIn 170ms var(--spring);
}
.spot-top-row { display: flex; align-items: center; gap: 7px; }
.spot-search-pill {
  flex: 1;
  height: 40px;
  padding: 0 14px;
  border-radius: 9999px;
  display: flex;
  align-items: center;
  gap: 8px;
  background: rgba(246, 250, 255, 0.84);
  border: 1px solid rgba(255, 255, 255, 0.82);
  box-shadow: inset 0 1px 0 #FFFFFF, 0 12px 30px -8px rgba(4, 18, 48, 0.34);
  backdrop-filter: blur(26px) saturate(1.4);
  -webkit-backdrop-filter: blur(26px) saturate(1.4);
  color: #14181F;
}
.spot-search-pill input {
  border: none;
  background: transparent;
  outline: none;
  width: 100%;
  font-family: var(--font-display);
  font-size: 13.5px;
  color: inherit;
}
.spot-orb {
  width: 40px;
  height: 40px;
  border-radius: 9999px;
  border: 1px solid rgba(255, 255, 255, 0.80);
  background: rgba(242, 248, 255, 0.78);
  box-shadow: inset 0 1px 0 #FFFFFF, 0 8px 20px -6px rgba(4, 18, 48, 0.30);
  backdrop-filter: blur(22px);
  color: #14181F;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  flex-shrink: 0;
  transition: transform 140ms var(--spring), background 140ms ease, color 140ms ease;
}
.spot-orb:hover { transform: scale(1.06); }
.spot-orb.active { background: var(--accent); color: #FFFFFF; border-color: rgba(255,255,255,0.65); }

.spot-apps-panel {
  border-radius: 20px;
  padding: 12px 14px;
  background: rgba(235, 247, 255, 0.82);
  border: 1px solid rgba(255, 255, 255, 0.78);
  box-shadow: inset 0 1px 0 #FFFFFF, 0 18px 40px -10px rgba(4, 18, 48, 0.38);
  backdrop-filter: blur(28px) saturate(1.4);
  -webkit-backdrop-filter: blur(28px) saturate(1.4);
  color: #14181F;
}
.spot-apps-grid { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; margin-top: 8px; }
.spot-app-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  padding: 7px 4px;
  border-radius: 12px;
  border: none;
  background: transparent;
  color: inherit;
  cursor: pointer;
  font-size: 11px;
  font-weight: 500;
  transition: background-color 120ms ease, transform 120ms var(--spring);
}
.spot-app-tile:hover { background: rgba(var(--accent-rgb), 0.14); transform: translateY(-1px); }

/* ============================================================================
   DESKTOP LIQUID GLASS WIDGETS (Top-left like `frame_01..28`, adapts to Icon Style!)
   ============================================================================ */
.desktop-widgets {
  position: absolute;
  top: 38px;
  left: 12px;
  z-index: 6;
  display: flex;
  gap: 8px;
  pointer-events: none;
}
.d-widget {
  width: 78px;
  height: 78px;
  border-radius: 16px;
  padding: 8px;
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  border: 1px solid rgba(255, 255, 255, 0.50);
  box-shadow: 0 8px 20px -6px rgba(4, 16, 40, 0.30);
  backdrop-filter: blur(18px) saturate(1.3);
  transition: background 220ms ease, color 220ms ease, border-color 220ms ease;
}
.w-cal { background: rgba(255, 255, 255, 0.90); color: #14181F; }
.w-weather { background: rgba(112, 136, 154, 0.56); color: #FFFFFF; }
.desktop-widgets.style-dark .w-cal,
.desktop-widgets.style-dark .w-weather { background: rgba(24, 28, 36, 0.84); color: #F2F6FC; border-color: rgba(255,255,255,0.18); }
.desktop-widgets.style-clear .w-cal,
.desktop-widgets.style-clear .w-weather { background: rgba(240, 248, 255, 0.24); color: #FFFFFF; border-color: rgba(255,255,255,0.62); }
.desktop-widgets.style-tinted .w-cal,
.desktop-widgets.style-tinted .w-weather { background: rgba(var(--accent-rgb), 0.38); color: #EAF4FF; border-color: rgba(255,255,255,0.45); }

/* Auto-fit Floating Windows Area */
.stage-windows {
  position: relative;
  z-index: 12;
  flex: 1;
  min-height: 0;
  padding: 12px 14px 72px;
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(195px, 1fr));
  grid-auto-rows: 1fr;
  gap: 10px;
  align-items: stretch;
  transition: padding-bottom 220ms var(--spring);
}
.stage-windows.full-bottom { padding-bottom: 14px; }

.tahoe-glass-surface {
  box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.72), 0 18px 44px -12px rgba(8, 24, 58, 0.34);
  border: 1px solid rgba(255, 255, 255, 0.58);
  color: var(--on-surface);
}
.tahoe-glass-dark {
  box-shadow: inset 0 1px 0 0 rgba(255, 255, 255, 0.22), 0 20px 46px -12px rgba(4, 8, 16, 0.65);
  border: 1px solid rgba(255, 255, 255, 0.16);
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
  transition: opacity 220ms var(--spring), border-radius 200ms var(--spring), background-color 200ms ease;
}
.win-maximized { grid-column: 1 / -1; grid-row: 1 / -1; }

.win-titlebar {
  padding: 8px 12px;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  border-bottom: 1px solid rgba(120, 140, 165, 0.18);
  font-size: 12px;
  font-weight: 600;
  flex-shrink: 0;
}
.tahoe-glass-dark .win-titlebar { border-bottom-color: rgba(255, 255, 255, 0.10); }

/* Floating Tahoe 26 Pill Toolbar inside windows (`frame_01`, `frame_03`) */
.tahoe-toolbar-pill {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  padding: 2px 8px;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.80);
  box-shadow: 0 2px 6px rgba(10, 22, 48, 0.08);
  font-size: 11px;
  color: inherit;
}
.tahoe-glass-dark .tahoe-toolbar-pill {
  background: rgba(255, 255, 255, 0.12);
  border-color: rgba(255, 255, 255, 0.16);
}

/* Authentic macOS Traffic Lights (`#FF5F57`, `#FEBC2E`, `#28C840`) */
.traffic-lights { display: flex; align-items: center; gap: 6px; flex-shrink: 0; }
.tl {
  width: 12.5px;
  height: 12.5px;
  border-radius: 9999px;
  border: 0.5px solid rgba(0, 0, 0, 0.14);
  padding: 0;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 8.5px;
  font-weight: 800;
  line-height: 1;
  color: transparent;
  cursor: pointer;
  transition: transform 140ms var(--spring), color 110ms ease;
}
.traffic-lights:hover .tl { color: rgba(0, 0, 0, 0.62); }
.tl:hover { transform: scale(1.18); }
.tl-r { background: #FF5F57; }
.tl-y { background: #FEBC2E; }
.tl-g { background: #28C840; }

.win-body { display: grid; grid-template-columns: 114px 1fr; flex: 1; min-height: 0; overflow: hidden; padding: 6px; gap: 6px; }
/* Floating Liquid Glass Sidebar Island (`frame_01`, `frame_15`) */
.win-sidebar {
  padding: 8px 6px;
  border-radius: 12px;
  border: 1px solid rgba(255, 255, 255, 0.52);
  background: rgba(255, 255, 255, 0.42);
  display: flex;
  flex-direction: column;
  gap: 3px;
}
.tahoe-glass-dark .win-sidebar { background: rgba(255, 255, 255, 0.08); border-color: rgba(255, 255, 255, 0.12); }
.sb-heading { font-size: 10.5px; font-weight: 600; opacity: 0.65; padding: 0 6px 2px; }
.sb-item { padding: 4px 7px; border-radius: 8px; display: flex; align-items: center; gap: 5px; font-size: 11.5px; }
.sb-item.active { background: var(--accent); color: #FFFFFF; font-weight: 600; }

.win-content { padding: 8px; border-radius: 12px; background: rgba(255, 255, 255, 0.58); display: flex; flex-direction: column; gap: 8px; flex: 1; min-height: 0; overflow: hidden; }
.tahoe-glass-dark .win-content { background: rgba(14, 18, 24, 0.50); }
.win-pane {
  flex: 1;
  padding: 10px 12px;
  display: flex;
  flex-direction: column;
  gap: 7px;
  min-height: 0;
  overflow: hidden;
  background: rgba(255, 255, 255, 0.52);
}
.tahoe-glass-dark .win-pane { background: rgba(14, 18, 24, 0.48); }

.crate-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; }
.crate-tile {
  padding: 7px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.72);
  border: 1px solid rgba(255, 255, 255, 0.65);
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}
.tahoe-glass-dark .crate-tile { background: rgba(34, 42, 54, 0.72); border-color: rgba(255, 255, 255, 0.12); }
.crate-name { font-size: 11.5px; font-weight: 600; display: block; }
.crate-sub { font-family: var(--font-mono); font-size: 10.5px; opacity: 0.78; display: block; }

.term-body {
  flex: 1;
  padding: 11px;
  display: flex;
  flex-direction: column;
  gap: 4px;
  font-family: var(--font-mono);
  font-size: 11.5px;
  background: rgba(18, 22, 29, 0.88);
  color: #E2ECF8;
  min-height: 0;
  overflow: hidden;
}

.url-bar {
  padding: 4px 12px;
  border-radius: 9999px;
  background: rgba(255, 255, 255, 0.82);
  border: 1px solid rgba(255, 255, 255, 0.85);
  box-shadow: 0 2px 6px rgba(10, 24, 52, 0.08);
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--on-surface-variant);
  text-align: center;
}
.tahoe-glass-dark .url-bar {
  background: rgba(32, 38, 48, 0.82);
  border-color: rgba(255, 255, 255, 0.14);
  color: var(--dark-on-surface-variant);
}

/* Interactive System Settings Tabs inside Preview */
.settings-tabs { display: flex; align-items: center; gap: 4px; overflow-x: auto; flex-shrink: 0; }
.settings-tab-btn {
  padding: 4px 9px;
  border-radius: 9999px;
  border: none;
  background: rgba(255, 255, 255, 0.72);
  color: var(--on-surface);
  font-size: 11px;
  font-weight: 600;
  cursor: pointer;
  flex-shrink: 0;
  transition: background-color 140ms var(--spring), color 140ms ease;
}
.tahoe-glass-dark .settings-tab-btn { background: rgba(40, 46, 58, 0.82); color: var(--dark-on-surface); }
.settings-tab-btn.active { background: var(--accent); color: #FFFFFF; }

.settings-row {
  padding: 7px 10px;
  border-radius: 10px;
  background: rgba(255, 255, 255, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.65);
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}
.tahoe-glass-dark .settings-row { background: rgba(30, 36, 46, 0.80); border-color: rgba(255, 255, 255, 0.10); }
.settings-panel { display: flex; flex-direction: column; gap: 6px; flex: 1; min-height: 0; overflow: hidden; }

/* ============================================================================
   AUTHENTIC macOS TAHOE 26 LIQUID GLASS FLOATING DOCK
   Dynamic widening + unclipped icon lift + downward-tail tooltip + 4 Icon Styles!
   ============================================================================ */
.dock-wrap-bottom-float { position: absolute; bottom: 0; left: 0; right: 0; z-index: 24; padding-bottom: 7px; display: flex; justify-content: center; pointer-events: none; }
.dock-wrap-bottom-float > * { pointer-events: auto; }
.dock-wrap-left { position: absolute; left: 7px; top: 36px; bottom: 7px; z-index: 24; display: flex; align-items: center; }
.dock-wrap-right { position: absolute; right: 7px; top: 36px; bottom: 7px; z-index: 24; display: flex; align-items: center; }

.preview-dock {
  padding: 6px 10px 4px 10px;
  border-radius: 26px;
  display: flex;
  flex-direction: row;
  align-items: flex-end;
  gap: 8px;
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.24) 0%, rgba(220, 240, 255, 0.10) 56%, rgba(255, 255, 255, 0.28) 100%) !important;
  border: 1px solid rgba(255, 255, 255, 0.72) !important;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.52), inset 0 -1.5px 0 rgba(255, 255, 255, 0.85), 0 14px 32px -8px rgba(4, 18, 48, 0.40) !important;
  transition: opacity 240ms var(--spring), transform 240ms var(--spring), padding 180ms var(--spring), gap 180ms var(--spring);
}
.preview-dock.tahoe-glass-dark {
  background: linear-gradient(180deg, rgba(32, 40, 52, 0.54) 0%, rgba(16, 20, 28, 0.42) 55%, rgba(28, 36, 48, 0.48) 100%) !important;
  border-color: rgba(255, 255, 255, 0.24) !important;
}
.preview-dock.vertical { flex-direction: column; align-items: center; padding: 10px 6px; gap: 6px; }

.dock-slot-btn {
  position: relative;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 3px;
  background: transparent;
  border: none;
  cursor: pointer;
  padding: 0;
  transition: margin 160ms var(--spring);
}
.dock-slot-btn.bouncing .classic-dock-icon { animation: dockBounce 720ms ease; }

/* Authentic macOS Tahoe 26 Frosted Capsule Tooltip WITH Downward Pointer Tail (`frame_06`) */
.dock-tip {
  position: absolute;
  bottom: calc(100% + 14px);
  left: 50%;
  transform: translateX(-50%) translateY(4px) scale(0.94);
  padding: 3px 10px;
  border-radius: 9999px;
  background: rgba(246, 250, 255, 0.94);
  color: #14181F;
  border: 1px solid rgba(255, 255, 255, 0.90);
  box-shadow: 0 6px 16px rgba(4, 16, 40, 0.24);
  font-size: 11px;
  font-weight: 600;
  white-space: nowrap;
  pointer-events: none;
  opacity: 0;
  transition: opacity 120ms ease, transform 160ms var(--spring);
}
.dock-tip::after {
  content: "";
  position: absolute;
  top: 100%;
  left: 50%;
  transform: translateX(-50%);
  border-width: 5px 5px 0 5px;
  border-style: solid;
  border-color: rgba(246, 250, 255, 0.94) transparent transparent transparent;
}
.dock-slot-btn:hover .dock-tip { opacity: 1; transform: translateX(-50%) translateY(0) scale(1); }
.preview-dock.vertical .dock-tip { display: none; }

.classic-dock-icon {
  width: 42px;
  height: 42px;
  border-radius: 11px;
  border: 1px solid rgba(255, 255, 255, 0.62);
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.55), 0 4px 10px rgba(8, 20, 44, 0.24);
  display: flex;
  align-items: center;
  justify-content: center;
  color: #FFFFFF;
  transition: transform 170ms var(--spring), width 170ms var(--spring), height 170ms var(--spring), background 180ms ease, color 180ms ease;
}
.d-finder { background: linear-gradient(180deg, #5AC8FA 0%, #007AFF 100%); }
.d-safari { background: linear-gradient(180deg, #38D3F0 0%, #0A84FF 100%); }
.d-term { background: linear-gradient(180deg, #2D323B 0%, #14171D 100%); color: #F2F6FC; }
.d-notes { background: linear-gradient(180deg, #FFD60A 0%, #FF9F0A 100%); color: #241900; }
.d-settings { background: linear-gradient(180deg, #989EA8 0%, #525760 100%); }
.d-glassforge { background: linear-gradient(180deg, var(--accent) 0%, var(--primary-container) 100%); color: #FFFFFF; }
.d-trash { background: linear-gradient(180deg, #E2E8F0 0%, #B4C0CE 100%); color: #334155; }

/* 4 Tahoe 26 Dock Icon Styles (`frame_15`, `t_240.0s`, `t_250.0s`) */
.classic-dock-icon.style-dark {
  background: linear-gradient(180deg, #262A33 0%, #14171D 100%) !important;
  border-color: rgba(255, 255, 255, 0.18) !important;
  color: var(--accent-dark) !important;
}
.classic-dock-icon.style-clear {
  background: linear-gradient(180deg, rgba(255, 255, 255, 0.44) 0%, rgba(215, 236, 255, 0.20) 100%) !important;
  border-color: rgba(255, 255, 255, 0.78) !important;
  color: #FFFFFF !important;
  backdrop-filter: blur(12px);
}
.classic-dock-icon.style-tinted {
  background: linear-gradient(180deg, rgba(var(--accent-rgb), 0.36) 0%, rgba(var(--accent-rgb), 0.62) 100%) !important;
  border-color: rgba(255, 255, 255, 0.46) !important;
  color: #EBF5FF !important;
}
.classic-dock-icon.d-glassforge {
  background: linear-gradient(180deg, var(--accent) 0%, var(--primary-container) 100%) !important;
  color: #FFFFFF !important;
}

.dock-dot { width: 4px; height: 4px; border-radius: 9999px; background: rgba(16, 24, 38, 0.78); }
.tahoe-glass-dark .dock-dot { background: rgba(255, 255, 255, 0.88); }
.dock-dot.off { background: transparent !important; }
.dock-sep-v { width: 1px; height: 32px; margin-bottom: 5px; background: rgba(255, 255, 255, 0.46); }
.dock-sep-h { height: 1px; width: 30px; margin: 3px 0; background: rgba(255, 255, 255, 0.46); }

/* Sliders */
.slider-card {
  display: flex;
  flex-direction: column;
  gap: 7px;
  padding: 12px 14px;
  border-radius: 12px;
  background: var(--surface-lowest);
  border: 1px solid var(--outline-variant);
}
.slider-card-low { background: var(--surface-low); }
.slider-head { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.slider-val { color: var(--accent); font-family: var(--font-mono); font-size: 11.5px; font-weight: 600; font-variant-numeric: tabular-nums; }
input[type="range"] { width: 100%; accent-color: var(--accent); cursor: pointer; }

/* Detail Tables & Metadata */
.export-table { width: 100%; border-collapse: collapse; text-align: left; }
.export-table th {
  padding: 8px 10px 8px 0;
  border-bottom: 1px solid var(--outline-variant);
  font-size: 11.5px;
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
  border-radius: 12px;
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

/* Tray Manager Modular Control Center Preview */
.qt-popover-wrap { position: relative; z-index: 15; padding: 14px; display: flex; justify-content: flex-end; }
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
.tray-icon-badge.primary { background: var(--accent); color: var(--on-primary); }

.icon-svg { width: 18px; height: 18px; display: inline-block; flex-shrink: 0; }
.icon-sm { width: 14px; height: 14px; }
.icon-lg { width: 22px; height: 22px; }
.text-primary { color: var(--accent); }
.text-secondary { color: var(--secondary); }
.row-between { display: flex; align-items: center; justify-content: space-between; gap: 8px; }
.row-gap-sm { display: flex; align-items: center; gap: 8px; }
.row-gap-xs { display: flex; align-items: center; gap: 5px; }
.divider-top { padding-top: 10px; border-top: 1px solid var(--surface-high); }
"##;
