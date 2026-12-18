pub const STUDIO_JS: &str = r##"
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
    dockSize: 40,
    dockPos: 'bottom',
    magnify: true,
    waveScale: 148,
    autohide: true,
    minimizeEffect: 'magic-lamp',
    minimizeDuration: 460,
    minimizeEasing: 'smoothstep',
    genieMesh: 36,
    themeMode: 'light',
    accent: 'emerald',
    reduceTransparency: false,
    focusMode: false,
    kawasePasses: 4,
    specularRim: 55,
    menubarBlur: 28,
    traySpacing: 10,
    trayMask: 15,
    trayMonochrome: true,
    trayCollapse: true,
    displayBrightness: 85,
    dwmHookMask: 15,
    dockHookMask: 15,
    menubarHookMask: 15,
    resolution: '1920×1080',
    multiWindow: true,
    windowMinimized: false,
    terminalMinimized: false,
    maximizedWindow: null,
    activeView: 'workbench'
  };

  var presetConfigs = {
    clear: { label: 'Clear Glass', rgb: '248, 249, 250', dark: false, blur: 28, opacity: 64 },
    tinted: { label: 'Tinted Mist', rgb: '218, 230, 215', dark: false, blur: 32, opacity: 70 },
    midnight: { label: 'Midnight Glass', rgb: '17, 20, 21', dark: true, blur: 24, opacity: 74 }
  };

  var accentHex = {
    emerald: '#00652C',
    amber: '#AC3400',
    berry: '#97344A',
    graphite: '#2E3132'
  };

  var trayBits = {
    glassforge: 1,
    wifi: 2,
    volume: 4,
    shield: 8,
    cloud: 16,
    bluetooth: 32
  };

  function postIpc(msg) {
    if (window.ipc && typeof window.ipc.postMessage === 'function') {
      window.ipc.postMessage(JSON.stringify(msg));
    }
  }

  function pushConfig() {
    postIpc({
      cmd: 'update_config',
      preset: state.preset,
      blur: state.blur,
      radius: state.radius,
      opacity: state.opacity,
      windows: state.windows,
      menubar: state.menubar,
      dock: state.dock,
      clearIcons: state.clearIcons,
      dockSize: state.dockSize,
      dockPos: state.dockPos,
      magnify: state.magnify,
      waveScale: state.waveScale,
      autohide: state.autohide,
      minimizeEffect: state.minimizeEffect,
      minimizeDuration: state.minimizeDuration,
      minimizeEasing: state.minimizeEasing,
      genieMesh: state.genieMesh,
      themeMode: state.themeMode,
      accent: state.accent,
      reduceTransparency: state.reduceTransparency,
      focusMode: state.focusMode,
      kawasePasses: state.kawasePasses,
      specularRim: state.specularRim,
      menubarBlur: state.menubarBlur,
      traySpacing: state.traySpacing,
      trayMask: state.trayMask,
      trayMonochrome: state.trayMonochrome,
      trayCollapse: state.trayCollapse,
      displayBrightness: state.displayBrightness,
      dwmHookMask: state.dwmHookMask,
      dockHookMask: state.dockHookMask,
      menubarHookMask: state.menubarHookMask
    });
  }

  // Multi-view Router
  window.__glassforgeNav = function (viewId) {
    state.activeView = viewId;
    document.querySelectorAll('.view-page').forEach(function (v) {
      if (v.id === 'view-' + viewId) v.classList.add('active');
      else v.classList.remove('active');
    });
    window.scrollTo(0, 0);
  };

  document.querySelectorAll('[data-nav]').forEach(function (el) {
    el.addEventListener('click', function (e) {
      e.preventDefault();
      window.__glassforgeNav(el.getAttribute('data-nav'));
    });
  });

  // Live Clock across previews
  function updateClocks() {
    var now = new Date();
    var days = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    var h = now.getHours();
    var ampm = h >= 12 ? 'PM' : 'AM';
    h = h % 12 || 12;
    var m = String(now.getMinutes()).padStart(2, '0');
    var str = days[now.getDay()] + ' ' + h + ':' + m + ' ' + ampm;
    ['preview-clock', 'tray-preview-clock'].forEach(function (id) {
      var el = document.getElementById(id);
      if (el) el.textContent = str;
    });
  }
  updateClocks();
  setInterval(updateClocks, 5000);

  function setSwitch(id, val) {
    var el = document.getElementById(id);
    if (el) el.setAttribute('aria-checked', val ? 'true' : 'false');
  }

  function setActiveByAttr(selector, attr, val) {
    document.querySelectorAll(selector).forEach(function (el) {
      if (el.getAttribute(attr) === val) el.classList.add('active');
      else el.classList.remove('active');
    });
  }

  function syncPreviewAndControls() {
    var cfg = presetConfigs[state.preset] || presetConfigs.clear;
    var isDark = state.themeMode === 'dark' || (state.themeMode === 'auto' && cfg.dark);
    var rgb = isDark ? '17, 20, 21' : cfg.rgb;
    var effOpacity = state.reduceTransparency ? Math.max(state.opacity, 88) : state.opacity;
    var alpha = (effOpacity / 100).toFixed(2);
    var bg = 'rgba(' + rgb + ', ' + alpha + ')';
    var blurCss = state.windows ? 'blur(' + state.blur + 'px)' : 'none';

    document.documentElement.style.setProperty('--accent', accentHex[state.accent] || '#00652C');

    // Workbench desktop preview windows
    var pWin = document.getElementById('preview-window');
    var pTerm = document.getElementById('preview-window-terminal');
    var pCC = document.getElementById('preview-control-center');
    var pDock = document.getElementById('preview-dock');
    var pDockWrap = document.getElementById('preview-dock-wrapper');
    var pDockSep = document.getElementById('preview-dock-separator');
    var pMenubar = document.getElementById('preview-menubar');

    [pWin, pTerm, pCC].forEach(function (el) {
      if (!el) return;
      el.style.background = bg;
      el.style.backdropFilter = blurCss;
      el.style.webkitBackdropFilter = blurCss;
      el.style.borderRadius = state.radius + 'px';
      if (isDark) { el.classList.add('tahoe-glass-dark'); el.classList.remove('tahoe-glass-surface'); }
      else { el.classList.add('tahoe-glass-surface'); el.classList.remove('tahoe-glass-dark'); }
    });
    if (pWin && !state.windowMinimized) pWin.style.opacity = state.windows ? '1' : '0.35';
    if (pTerm && !state.terminalMinimized) pTerm.style.opacity = state.windows ? '1' : '0.35';

    if (pMenubar) pMenubar.style.opacity = state.menubar ? '1' : '0';

    function getDockHiddenTransform() {
      if (state.dockPos === 'left') return 'translateX(-76%)';
      if (state.dockPos === 'right') return 'translateX(76%)';
      return 'translateY(76%)';
    }

    if (pDock && pDockWrap && pDockSep) {
      pDock.style.background = bg;
      pDock.style.backdropFilter = 'blur(' + state.blur + 'px)';
      pDock.style.webkitBackdropFilter = 'blur(' + state.blur + 'px)';
      if (isDark) { pDock.classList.add('tahoe-glass-dark'); pDock.classList.remove('tahoe-glass-surface'); }
      else { pDock.classList.add('tahoe-glass-surface'); pDock.classList.remove('tahoe-glass-dark'); }

      if (!state.dock) {
        pDock.style.opacity = '0';
        pDock.style.transform = getDockHiddenTransform();
        pDock.style.pointerEvents = 'none';
      } else if (state.autohide && !pDockWrap.matches(':hover')) {
        pDock.style.opacity = '0.14';
        pDock.style.transform = getDockHiddenTransform();
        pDock.style.pointerEvents = 'auto';
      } else {
        pDock.style.opacity = '1';
        pDock.style.transform = 'translate(0, 0)';
        pDock.style.pointerEvents = 'auto';
      }

      if (state.dockPos === 'left') {
        pDockWrap.className = 'dock-wrap-left';
        pDock.classList.add('vertical');
        pDockSep.className = 'dock-sep-h';
      } else if (state.dockPos === 'right') {
        pDockWrap.className = 'dock-wrap-right';
        pDock.classList.add('vertical');
        pDockSep.className = 'dock-sep-h';
      } else {
        pDockWrap.className = 'dock-wrap-bottom';
        pDock.classList.remove('vertical');
        pDockSep.className = 'dock-sep-v';
      }
    }

    document.querySelectorAll('.classic-dock-icon').forEach(function (ic) {
      ic.style.width = state.dockSize + 'px';
      ic.style.height = state.dockSize + 'px';
      if (state.clearIcons) ic.classList.add('clear-style');
      else ic.classList.remove('clear-style');
    });

    // Multi vs Single preview mode + Maximize state
    if (state.maximizedWindow === 'finder') {
      pWin.classList.remove('hidden');
      pWin.classList.add('col-span-full');
      pTerm.classList.remove('col-span-full');
      pTerm.classList.add('hidden');
      pCC.classList.add('hidden');
    } else if (state.maximizedWindow === 'terminal') {
      pTerm.classList.remove('hidden');
      pTerm.classList.add('col-span-full');
      pWin.classList.remove('col-span-full');
      pWin.classList.add('hidden');
      pCC.classList.add('hidden');
    } else {
      pWin.classList.remove('hidden', 'col-span-full');
      pTerm.classList.remove('col-span-full');
      if (state.multiWindow) {
        pTerm.classList.remove('hidden');
        pCC.classList.add('hidden');
        document.getElementById('btn-mode-multi').classList.add('active');
        document.getElementById('btn-mode-single').classList.remove('active');
      } else {
        pTerm.classList.add('hidden');
        pCC.classList.remove('hidden');
        document.getElementById('btn-mode-single').classList.add('active');
        document.getElementById('btn-mode-multi').classList.remove('active');
      }
    }

    // Sliders & readouts (Workbench + Details + Tray)
    document.getElementById('slider-blur').value = state.blur;
    document.getElementById('val-blur').textContent = state.blur + ' px';
    document.getElementById('slider-radius').value = state.radius;
    document.getElementById('val-radius').textContent = state.radius + ' px';
    document.getElementById('slider-opacity').value = state.opacity;
    document.getElementById('val-opacity').textContent = effOpacity + ' %';
    document.getElementById('slider-dock-size').value = state.dockSize;
    document.getElementById('val-dock-size').textContent = state.dockSize + ' px';
    document.getElementById('slider-min-duration').value = state.minimizeDuration;
    document.getElementById('val-min-duration').textContent = state.minimizeDuration + ' ms';
    document.getElementById('preview-refraction-val').textContent = state.blur + ' px';
    document.getElementById('preview-refraction-bar').style.width = Math.round((state.blur / 48) * 100) + '%';
    document.getElementById('preview-meta').textContent = state.resolution + ' · ' + cfg.label + ' · ' + state.blur + ' px blur';

    // Detail sliders
    document.getElementById('slider-passes').value = state.kawasePasses;
    document.getElementById('val-passes').textContent = state.kawasePasses + ' passes';
    document.getElementById('slider-rim').value = state.specularRim;
    document.getElementById('val-rim').textContent = state.specularRim + ' %';
    document.getElementById('slider-mesh').value = state.genieMesh;
    document.getElementById('val-mesh').textContent = state.genieMesh + ' rows';
    document.getElementById('slider-wave').value = state.waveScale;
    document.getElementById('val-wave').textContent = (state.waveScale / 100).toFixed(2) + '×';
    document.getElementById('slider-mb-blur').value = state.menubarBlur;
    document.getElementById('val-mb-blur').textContent = state.menubarBlur + ' px';
    document.getElementById('slider-mb-spacing').value = state.traySpacing;
    document.getElementById('val-mb-spacing').textContent = state.traySpacing + ' px';
    document.getElementById('slider-tray-spacing').value = state.traySpacing;
    document.getElementById('val-tray-spacing').textContent = state.traySpacing + ' px';
    document.getElementById('qt-slider-blur').value = state.blur;
    document.getElementById('qt-val-blur').textContent = state.blur + ' px';
    document.getElementById('qt-slider-bright').value = state.displayBrightness;
    document.getElementById('qt-val-bright').textContent = state.displayBrightness + ' %';

    // Switches
    setSwitch('switch-windows', state.windows);
    setSwitch('switch-menubar', state.menubar);
    setSwitch('switch-dock', state.dock);
    setSwitch('switch-icons', state.clearIcons);
    setSwitch('switch-magnify', state.magnify);
    setSwitch('switch-autohide', state.autohide);
    setSwitch('switch-reduce-transparency', state.reduceTransparency);
    setSwitch('switch-monochrome', state.trayMonochrome);
    setSwitch('switch-collapse', state.trayCollapse);

    // Preset cards & segmented buttons
    document.querySelectorAll('.preset-card').forEach(function (c) {
      var b = c.querySelector('.preset-badge');
      if (c.getAttribute('data-preset') === state.preset) { c.classList.add('active'); b.textContent = 'Active'; }
      else { c.classList.remove('active'); b.textContent = 'Select'; }
    });
    setActiveByAttr('.dock-pos-btn', 'data-dock-pos', state.dockPos);
    setActiveByAttr('.min-effect-btn', 'data-min-effect', state.minimizeEffect);
    setActiveByAttr('.easing-btn', 'data-easing', state.minimizeEasing);
    setActiveByAttr('.theme-mode-btn', 'data-theme-mode', state.themeMode);
    setActiveByAttr('.accent-swatch', 'data-accent', state.accent);
    setActiveByAttr('.qt-preset-btn', 'data-qt-preset', state.preset);

    // Sync Tray Manager switches + preview strip + Quick Toggle Popover
    var bridgedCount = 0;
    document.querySelectorAll('.tray-switch').forEach(function (sw) {
      var key = sw.getAttribute('data-tray-id');
      var on = (state.trayMask & (trayBits[key] || 0)) !== 0;
      if (on) bridgedCount++;
      sw.setAttribute('aria-checked', on ? 'true' : 'false');
      var chip = sw.parentElement.querySelector('.tray-state-chip');
      if (chip) {
        chip.textContent = on ? 'Always Show' : 'Overflow';
        chip.className = on ? 'tray-state-chip dll-chip' : 'tray-state-chip dll-chip muted';
      }
      var pIcon = document.querySelector('[data-preview-tray="' + key + '"]');
      if (pIcon) {
        if (on) pIcon.classList.remove('hidden');
        else pIcon.classList.add('hidden');
      }
    });
    var trayBadge = document.getElementById('tray-bridge-count');
    if (trayBadge) trayBadge.textContent = bridgedCount + ' / 6 Icons Bridged';
    var trayStrip = document.getElementById('preview-tray-strip');
    if (trayStrip) trayStrip.style.gap = state.traySpacing + 'px';

    var qtPanel = document.getElementById('quick-toggle-panel');
    if (qtPanel) {
      qtPanel.style.backdropFilter = 'blur(' + state.blur + 'px)';
      qtPanel.style.webkitBackdropFilter = 'blur(' + state.blur + 'px)';
      qtPanel.style.background = isDark ? 'rgba(17, 20, 21, 0.80)' : (state.preset === 'tinted' ? 'rgba(218, 230, 215, 0.84)' : 'rgba(248, 249, 250, 0.80)');
      if (isDark) { qtPanel.classList.add('tahoe-glass-dark'); qtPanel.classList.remove('tahoe-glass-surface'); }
      else { qtPanel.classList.add('tahoe-glass-surface'); qtPanel.classList.remove('tahoe-glass-dark'); }
    }

    syncQtTile('qt-glass', state.windows, 'Active');
    syncQtTile('qt-dock', state.dock, 'Classic');
    syncQtTile('qt-menubar', state.menubar, 'Bridged');
    syncQtTile('qt-focus', state.focusMode, 'On');

    // Sync DLL export hook switches
    syncMaskSwitches('dwm', state.dwmHookMask, 'dwm-active-hooks-count');
    syncMaskSwitches('dock', state.dockHookMask, 'dock-active-hooks-count');
    syncMaskSwitches('menubar', state.menubarHookMask, 'menubar-active-hooks-count');
  }

  function syncQtTile(id, on, onLabel) {
    var tile = document.getElementById(id);
    if (!tile) return;
    tile.setAttribute('aria-pressed', on ? 'true' : 'false');
    var sub = tile.querySelector('.qt-sub');
    if (sub) sub.textContent = on ? onLabel : 'Off';
  }

  function syncMaskSwitches(group, mask, badgeId) {
    var count = 0;
    document.querySelectorAll('.symbol-switch[data-group="' + group + '"]').forEach(function (sw) {
      var bit = Number(sw.getAttribute('data-bit'));
      var on = (mask & bit) !== 0;
      if (on) count++;
      sw.setAttribute('aria-checked', on ? 'true' : 'false');
    });
    var badge = document.getElementById(badgeId);
    if (badge) badge.textContent = count + ' / 4 Active';
  }

  // Host Rust -> UI Sync
  window.__glassforgeSync = function (payload) {
    if (!payload) return;
    if (payload.resolution) state.resolution = payload.resolution;
    if (payload.envBadge) {
      var eb = document.getElementById('env-badge');
      if (eb) eb.textContent = payload.envBadge;
    }
    if (payload.openView) {
      window.__glassforgeNav(payload.openView);
    }

    if (payload.config) {
      var c = payload.config;
      state.preset = c.preset || 'clear';
      state.blur = c.blur;
      state.radius = c.radius;
      state.opacity = c.opacity;
      state.windows = !!c.windows;
      state.menubar = !!c.menubar;
      state.dock = !!c.dock;
      state.clearIcons = !!c.clearIcons;
      state.applied = !!c.applied;
      state.dockSize = c.dockSize;
      state.dockPos = c.dockPos || 'bottom';
      state.magnify = !!c.magnify;
      state.waveScale = c.waveScale;
      state.autohide = !!c.autohide;
      state.minimizeEffect = c.minimizeEffect || 'magic-lamp';
      state.minimizeDuration = c.minimizeDuration;
      state.minimizeEasing = c.minimizeEasing || 'smoothstep';
      state.genieMesh = c.genieMesh;
      state.themeMode = c.themeMode || 'light';
      state.accent = c.accent || 'emerald';
      state.reduceTransparency = !!c.reduceTransparency;
      state.focusMode = !!c.focusMode;
      state.kawasePasses = c.kawasePasses;
      state.specularRim = c.specularRim;
      state.menubarBlur = c.menubarBlur;
      state.traySpacing = c.traySpacing;
      state.trayMask = c.trayMask;
      state.trayMonochrome = !!c.trayMonochrome;
      state.trayCollapse = !!c.trayCollapse;
      state.displayBrightness = c.displayBrightness;
      state.dwmHookMask = c.dwmHookMask;
      state.dockHookMask = c.dockHookMask;
      state.menubarHookMask = c.menubarHookMask;
    }

    if (payload.telemetry) {
      var t = payload.telemetry;
      var daemonPid = document.getElementById('daemon-pid-text');
      if (daemonPid) daemonPid.textContent = 'PID ' + t.daemon_pid + ' · ' + t.daemon_mem_mb.toFixed(1) + ' MB · Native IPC';

      var optExp = document.getElementById('opt-explorer');
      var optDwm = document.getElementById('opt-dwm');
      if (optExp) optExp.textContent = 'explorer.exe (PID ' + t.explorer_pid + ')';
      if (optDwm) optDwm.textContent = 'dwm.exe (PID ' + t.dwm_pid + ')';

      var dwmPidEl = document.getElementById('dwm-host-pid');
      var dockPidEl = document.getElementById('dock-host-pid');
      var mbPidEl = document.getElementById('menubar-host-pid');
      if (dwmPidEl) dwmPidEl.textContent = 'dwm.exe (PID ' + t.dwm_pid + ')';
      if (dockPidEl) dockPidEl.textContent = 'explorer.exe (PID ' + t.explorer_pid + ')';
      if (mbPidEl) mbPidEl.textContent = 'explorer.exe (PID ' + t.explorer_pid + ')';

      ['dwm-mem', 'dock-mem', 'menubar-mem'].forEach(function (id, idx) {
        var el = document.getElementById(id);
        if (el) el.textContent = Math.max(1.4, (t.daemon_mem_mb * [0.34, 0.24, 0.14][idx])).toFixed(1) + ' MB';
      });

      var hashes = [];
      (t.dlls || []).forEach(function (d, idx) {
        var chip = document.getElementById('dll-status-' + idx);
        if (chip) {
          if (!d.verified) { chip.textContent = 'Missing'; chip.className = 'dll-chip missing'; }
          else if (d.active) { chip.textContent = 'Injected · ' + d.latency_ms.toFixed(1) + ' ms'; chip.className = 'dll-chip'; }
          else { chip.textContent = 'Verified · ' + d.latency_ms.toFixed(1) + ' ms'; chip.className = 'dll-chip muted'; }
        }
        hashes.push(d.name + ': ' + d.sha256_short);

        // Update each detail page metrics
        var pfx = d.id;
        var badge = document.getElementById(pfx + '-status-badge');
        var stText = document.getElementById(pfx + '-status-text');
        var ov = document.getElementById(pfx + '-metric-overhead');
        var shaHash = document.getElementById(pfx + '-sha-hash');
        var binPath = document.getElementById(pfx + '-bin-path');
        var ejectLbl = document.getElementById(pfx + '-eject-label');
        var reinjLbl = document.getElementById(pfx + '-reinject-label');

        if (badge && stText) {
          if (d.active) {
            badge.className = 'status-badge';
            stText.textContent = 'Injected · ' + d.latency_ms.toFixed(1) + ' ms';
          } else {
            badge.className = 'status-badge ejected';
            stText.textContent = 'Ejected · Native Win11';
          }
        }
        if (ov) ov.textContent = (d.active ? d.latency_ms.toFixed(1) : '0.0') + ' ms';
        if (shaHash) shaHash.textContent = d.sha256_short.slice(0, 4) + '…' + d.sha256_short.slice(-4) + ' · Verified';
        if (binPath) { binPath.textContent = d.binary_path; binPath.title = d.binary_path; }
        if (ejectLbl) ejectLbl.textContent = d.active ? 'Eject DLL' : 'Ejected';
        if (reinjLbl) reinjLbl.textContent = d.active ? 'Re-inject DLL' : 'Inject DLL';

        if (idx === 0) {
          var pDwm = document.getElementById('preview-dwm-ms');
          if (pDwm) pDwm.textContent = d.latency_ms.toFixed(1) + ' ms';
        }
      });

      var verifyNote = document.getElementById('verify-note');
      if (verifyNote) {
        verifyNote.textContent = t.sha_ok ? 'SHA-256 OK' : 'DLL Check Failed';
        verifyNote.title = hashes.join('\n');
      }

      var masterBadge = document.getElementById('master-status-badge');
      var masterText = document.getElementById('master-status-text');
      var btnApplyLabel = document.getElementById('btn-apply-label');
      var btnInjectLabel = document.getElementById('btn-inject-label');
      var qtLatency = document.getElementById('qt-total-ms');
      if (qtLatency) qtLatency.textContent = t.total_latency_ms.toFixed(1) + ' ms';

      if (!t.sha_ok) {
        masterBadge.className = 'status-badge warn';
        masterText.textContent = t.verified_count + '/' + t.total_count + ' DLLs Ready';
      } else if (t.applied) {
        masterBadge.className = 'status-badge';
        btnApplyLabel.textContent = 'Tahoe Glass Active';
        btnInjectLabel.textContent = 'Re-inject DLLs';
        masterText.textContent = t.active_count + '/' + t.total_count + ' DLLs Injected · ' + t.total_latency_ms.toFixed(1) + ' ms';
      } else if (payload.restored) {
        masterBadge.className = 'status-badge';
        btnApplyLabel.textContent = 'Apply Tahoe Glass';
        btnInjectLabel.textContent = 'Inject DLLs';
        masterText.textContent = 'Win11 Shell Restored';
      } else {
        masterBadge.className = 'status-badge';
        btnApplyLabel.textContent = 'Apply Tahoe Glass';
        btnInjectLabel.textContent = 'Inject DLLs';
        masterText.textContent = t.verified_count + '/' + t.total_count + ' DLLs Verified · ' + t.total_latency_ms.toFixed(1) + ' ms';
      }

      // Sync real IPC Event Stream to all 3 detail views
      var logs = t.ipc_logs || [];
      ['dwm-ipc-log', 'dock-ipc-log', 'menubar-ipc-log'].forEach(function (logId) {
        var ul = document.getElementById(logId);
        if (!ul) return;
        ul.innerHTML = '';
        logs.slice(0, 5).forEach(function (line) {
          var li = document.createElement('li');
          li.textContent = line;
          ul.appendChild(li);
        });
      });
    }

    syncPreviewAndControls();
  };

  // --- Event Bindings ---
  document.querySelectorAll('.preset-card').forEach(function (card) {
    function pick() {
      var key = card.getAttribute('data-preset');
      state.preset = key;
      var cfg = presetConfigs[key];
      state.blur = cfg.blur;
      state.opacity = cfg.opacity;
      state.themeMode = cfg.dark ? 'dark' : 'light';
      syncPreviewAndControls();
      pushConfig();
    }
    card.addEventListener('click', pick);
    card.addEventListener('keydown', function (e) { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); pick(); } });
  });

  function bindBoolSwitch(id, prop) {
    var el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('click', function () {
      state[prop] = !state[prop];
      syncPreviewAndControls();
      pushConfig();
    });
  }
  bindBoolSwitch('switch-windows', 'windows');
  bindBoolSwitch('switch-menubar', 'menubar');
  bindBoolSwitch('switch-dock', 'dock');
  bindBoolSwitch('switch-icons', 'clearIcons');
  bindBoolSwitch('switch-magnify', 'magnify');
  bindBoolSwitch('switch-autohide', 'autohide');
  bindBoolSwitch('switch-reduce-transparency', 'reduceTransparency');
  bindBoolSwitch('switch-monochrome', 'trayMonochrome');
  bindBoolSwitch('switch-collapse', 'trayCollapse');

  function bindNumSlider(id, prop) {
    var el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('input', function (e) {
      state[prop] = Number(e.target.value);
      syncPreviewAndControls();
      pushConfig();
    });
  }
  bindNumSlider('slider-blur', 'blur');
  bindNumSlider('slider-radius', 'radius');
  bindNumSlider('slider-opacity', 'opacity');
  bindNumSlider('slider-dock-size', 'dockSize');
  bindNumSlider('slider-min-duration', 'minimizeDuration');
  bindNumSlider('slider-passes', 'kawasePasses');
  bindNumSlider('slider-rim', 'specularRim');
  bindNumSlider('slider-mesh', 'genieMesh');
  bindNumSlider('slider-wave', 'waveScale');
  bindNumSlider('slider-mb-blur', 'menubarBlur');
  bindNumSlider('slider-mb-spacing', 'traySpacing');
  bindNumSlider('slider-tray-spacing', 'traySpacing');
  bindNumSlider('qt-slider-blur', 'blur');
  bindNumSlider('qt-slider-bright', 'displayBrightness');

  function bindSeg(selector, attr, prop) {
    document.querySelectorAll(selector).forEach(function (btn) {
      btn.addEventListener('click', function () {
        state[prop] = btn.getAttribute(attr);
        syncPreviewAndControls();
        pushConfig();
      });
    });
  }
  bindSeg('.dock-pos-btn', 'data-dock-pos', 'dockPos');
  bindSeg('.min-effect-btn', 'data-min-effect', 'minimizeEffect');
  bindSeg('.easing-btn', 'data-easing', 'minimizeEasing');
  bindSeg('.theme-mode-btn', 'data-theme-mode', 'themeMode');
  bindSeg('.accent-swatch', 'data-accent', 'accent');

  document.querySelectorAll('.qt-preset-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var key = btn.getAttribute('data-qt-preset');
      state.preset = key;
      var cfg = presetConfigs[key];
      state.blur = cfg.blur;
      state.opacity = cfg.opacity;
      state.themeMode = cfg.dark ? 'dark' : 'light';
      syncPreviewAndControls();
      pushConfig();
    });
  });

  // Tray switches
  document.querySelectorAll('.tray-switch').forEach(function (sw) {
    sw.addEventListener('click', function () {
      var key = sw.getAttribute('data-tray-id');
      state.trayMask ^= (trayBits[key] || 0);
      syncPreviewAndControls();
      pushConfig();
    });
  });

  // Quick Toggle Tiles
  var qtMap = { 'qt-glass': 'windows', 'qt-dock': 'dock', 'qt-menubar': 'menubar', 'qt-focus': 'focusMode' };
  Object.keys(qtMap).forEach(function (id) {
    var el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('click', function () {
      var prop = qtMap[id];
      state[prop] = !state[prop];
      syncPreviewAndControls();
      pushConfig();
    });
  });

  // Per-DLL Export Hook Switches
  document.querySelectorAll('.symbol-switch').forEach(function (sw) {
    sw.addEventListener('click', function () {
      var group = sw.getAttribute('data-group');
      var bit = Number(sw.getAttribute('data-bit'));
      if (group === 'dwm') state.dwmHookMask ^= bit;
      else if (group === 'dock') state.dockHookMask ^= bit;
      else if (group === 'menubar') state.menubarHookMask ^= bit;
      syncPreviewAndControls();
      pushConfig();
    });
  });

  // Action Buttons
  document.getElementById('btn-apply').addEventListener('click', function () { postIpc({ cmd: 'apply' }); });
  document.getElementById('btn-inject').addEventListener('click', function () {
    var target = document.getElementById('injector-target').value;
    if (target === 'dwm') postIpc({ cmd: 'reinject_dll', target: 'dwm' });
    else if (target === 'explorer') { postIpc({ cmd: 'reinject_dll', target: 'dock' }); postIpc({ cmd: 'reinject_dll', target: 'menubar' }); }
    else postIpc({ cmd: 'apply' });
  });
  document.getElementById('btn-restore').addEventListener('click', function () { postIpc({ cmd: 'restore' }); });
  document.getElementById('btn-verify').addEventListener('click', function () {
    document.getElementById('verify-note').textContent = 'Checking…';
    postIpc({ cmd: 'verify' });
  });
  document.getElementById('btn-restart-daemon').addEventListener('click', function () {
    document.getElementById('daemon-status-text').textContent = 'Restarting…';
    postIpc({ cmd: 'restart_daemon' });
    setTimeout(function () { document.getElementById('daemon-status-text').textContent = 'Running'; }, 350);
  });
  document.getElementById('btn-sync-tray').addEventListener('click', function () {
    var lbl = document.getElementById('btn-sync-label');
    lbl.textContent = 'Syncing…';
    postIpc({ cmd: 'sync_tray' });
    setTimeout(function () { lbl.textContent = 'Tray Synced'; }, 260);
    setTimeout(function () { lbl.textContent = 'Sync Tray Bridge'; }, 1400);
  });

  ['dwm', 'dock', 'menubar'].forEach(function (id) {
    document.querySelectorAll('[data-reinject="' + id + '"]').forEach(function (b) {
      b.addEventListener('click', function () { postIpc({ cmd: 'reinject_dll', target: id }); });
    });
    document.querySelectorAll('[data-eject="' + id + '"]').forEach(function (b) {
      b.addEventListener('click', function () { postIpc({ cmd: 'eject_dll', target: id }); });
    });
    document.querySelectorAll('[data-verify="' + id + '"]').forEach(function (b) {
      b.addEventListener('click', function () { postIpc({ cmd: 'verify' }); });
    });
  });

  var btnTraceDwm = document.getElementById('btn-trace-dwm');
  if (btnTraceDwm) btnTraceDwm.addEventListener('click', function () { postIpc({ cmd: 'capture_trace', target: 'dwm' }); });
  var btnTraceDock = document.getElementById('btn-trace-dock');
  if (btnTraceDock) btnTraceDock.addEventListener('click', function () {
    postIpc({ cmd: 'capture_trace', target: 'dock' });
    window.__glassforgeNav('workbench');
    setTimeout(function () { document.getElementById('btn-test-minimize').click(); }, 120);
  });

  // Preview Mode + Dock Wave Hover + Sliding Auto-Hide + Maximize + Magic Lamp / Scale Minimize
  document.getElementById('btn-mode-single').addEventListener('click', function () { state.maximizedWindow = null; state.multiWindow = false; syncPreviewAndControls(); });
  document.getElementById('btn-mode-multi').addEventListener('click', function () { state.maximizedWindow = null; state.multiWindow = true; syncPreviewAndControls(); });

  var dockIcons = Array.prototype.slice.call(document.querySelectorAll('.classic-dock-icon'));
  var previewDock = document.getElementById('preview-dock');
  var previewDockWrap = document.getElementById('preview-dock-wrapper');
  function hiddenDockTx() {
    if (state.dockPos === 'left') return 'translateX(-76%)';
    if (state.dockPos === 'right') return 'translateX(76%)';
    return 'translateY(76%)';
  }
  dockIcons.forEach(function (icon, idx) {
    icon.addEventListener('mouseenter', function () {
      if (!state.magnify) return;
      var peak = state.waveScale / 100;
      var mid = 1 + (peak - 1) * 0.46;
      var far = 1 + (peak - 1) * 0.16;
      var axis = state.dockPos === 'bottom' ? 'translateY(-8px)' : (state.dockPos === 'left' ? 'translateX(6px)' : 'translateX(-6px)');
      dockIcons.forEach(function (other, j) {
        var dist = Math.abs(idx - j);
        if (dist === 0) other.style.transform = 'scale(' + peak.toFixed(2) + ') ' + axis;
        else if (dist === 1) other.style.transform = 'scale(' + mid.toFixed(2) + ')';
        else if (dist === 2) other.style.transform = 'scale(' + far.toFixed(2) + ')';
        else other.style.transform = 'scale(1)';
      });
    });
  });
  previewDockWrap.addEventListener('mouseleave', function () {
    dockIcons.forEach(function (o) { o.style.transform = 'scale(1)'; });
    if (state.dock && state.autohide) {
      previewDock.style.opacity = '0.14';
      previewDock.style.transform = hiddenDockTx();
    }
  });
  previewDockWrap.addEventListener('mouseenter', function () {
    if (state.dock && state.autohide) {
      previewDock.style.opacity = '1';
      previewDock.style.transform = 'translate(0, 0)';
    }
  });

  function peekDockForMinimize() {
    if (state.dock && state.autohide) {
      previewDock.style.opacity = '1';
      previewDock.style.transform = 'translate(0, 0)';
      setTimeout(function () {
        if (state.dock && state.autohide && !previewDockWrap.matches(':hover')) {
          previewDock.style.opacity = '0.14';
          previewDock.style.transform = hiddenDockTx();
        }
      }, state.minimizeDuration + 320);
    }
  }

  var animating = { windowMinimized: false, terminalMinimized: false };
  function easeCurve(p) {
    if (state.minimizeEasing === 'quartic') return p < 0.5 ? 8 * p * p * p * p : 1 - Math.pow(-2 * p + 2, 4) / 2;
    if (state.minimizeEasing === 'snappy') return 1 - Math.pow(1 - p, 3);
    return p * p * (3 - 2 * p);
  }

  function animateMinimize(winEl, dockEl, stateKey, syncBtn) {
    if (animating[stateKey]) return;
    animating[stateKey] = true;
    var toMin = !state[stateKey];
    var wr = winEl.getBoundingClientRect();
    var dr = dockEl.getBoundingClientRect();
    var dx = (dr.left + dr.width / 2) - (wr.left + wr.width / 2);
    var dy = (dr.top + dr.height / 2) - (wr.top + wr.height / 2);
    var txPct = Math.max(5, Math.min(95, ((dr.left + dr.width / 2) - wr.left) / Math.max(1, wr.width) * 100));
    var dur = state.minimizeEffect === 'magic-lamp' ? state.minimizeDuration : Math.round(state.minimizeDuration * 0.65);
    var start = null;
    winEl.style.transition = 'none';
    winEl.style.visibility = 'visible';

    function step(ts) {
      if (!start) start = ts;
      var raw = Math.min(1, (ts - start) / dur);
      var p = toMin ? raw : 1 - raw;
      var e = easeCurve(p);

      if (state.minimizeEffect === 'magic-lamp') {
        var leftPts = [], rightPts = [], steps = 10;
        for (var i = 0; i <= steps; i++) {
          var yn = i / steps;
          var curve = yn * yn * (3 - 2 * yn);
          var sq = e * (0.15 + 0.85 * curve);
          var lx = (txPct - 4) * sq;
          var rx = 100 - (100 - (txPct + 4)) * sq;
          var yp = (yn * 100).toFixed(1);
          leftPts.push(lx.toFixed(1) + '% ' + yp + '%');
          rightPts.unshift(rx.toFixed(1) + '% ' + yp + '%');
        }
        winEl.style.clipPath = 'polygon(' + leftPts.concat(rightPts).join(', ') + ')';
        winEl.style.transform = 'translate(' + (dx * e * 0.45).toFixed(1) + 'px,' + (dy * e * 0.82).toFixed(1) + 'px) scaleY(' + (1 - 0.82 * e).toFixed(3) + ')';
        winEl.style.opacity = String((1 - 0.75 * e * e).toFixed(2));
      } else {
        var sc = 1 - 0.88 * e;
        winEl.style.clipPath = 'none';
        winEl.style.transform = 'translate(' + (dx * e).toFixed(1) + 'px,' + (dy * e).toFixed(1) + 'px) scale(' + sc.toFixed(3) + ')';
        winEl.style.opacity = String((1 - e).toFixed(2));
      }

      if (raw < 1) {
        requestAnimationFrame(step);
      } else {
        state[stateKey] = toMin;
        animating[stateKey] = false;
        winEl.style.transition = '';
        if (toMin) {
          winEl.style.visibility = 'hidden';
          if (syncBtn) document.getElementById('btn-test-minimize-label').textContent = 'Restore';
        } else {
          winEl.style.clipPath = 'none';
          winEl.style.transform = 'none';
          winEl.style.opacity = state.windows ? '1' : '0.35';
          if (syncBtn) document.getElementById('btn-test-minimize-label').textContent = 'Minimize';
        }
      }
    }
    requestAnimationFrame(step);
  }

  var pWin = document.getElementById('preview-window');
  var pTerm = document.getElementById('preview-window-terminal');
  var dFinder = document.getElementById('dock-icon-finder');
  var dTerm = document.getElementById('dock-icon-terminal');
  document.getElementById('btn-preview-minimize').addEventListener('click', function () { peekDockForMinimize(); animateMinimize(pWin, dFinder, 'windowMinimized', true); });
  dFinder.addEventListener('click', function () { animateMinimize(pWin, dFinder, 'windowMinimized', true); });
  document.getElementById('btn-test-minimize').addEventListener('click', function () { peekDockForMinimize(); animateMinimize(pWin, dFinder, 'windowMinimized', true); });
  document.getElementById('btn-preview-minimize-terminal').addEventListener('click', function () { if (state.multiWindow) { peekDockForMinimize(); animateMinimize(pTerm, dTerm, 'terminalMinimized', false); } });
  dTerm.addEventListener('click', function () { if (!state.multiWindow) { state.multiWindow = true; syncPreviewAndControls(); } animateMinimize(pTerm, dTerm, 'terminalMinimized', false); });
  document.getElementById('btn-preview-maximize').addEventListener('click', function () {
    state.maximizedWindow = (state.maximizedWindow === 'finder') ? null : 'finder';
    syncPreviewAndControls();
  });
  document.getElementById('btn-preview-maximize-terminal').addEventListener('click', function () {
    state.maximizedWindow = (state.maximizedWindow === 'terminal') ? null : 'terminal';
    syncPreviewAndControls();
  });

  syncPreviewAndControls();
  postIpc({ cmd: 'init' });
})();
"##;
