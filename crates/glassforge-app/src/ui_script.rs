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
    maximizedWindow: null,
    activeView: 'workbench'
  };

  var presetConfigs = {
    clear: { label: 'Clear Glass', rgb: '248, 249, 250', dark: false, blur: 28, opacity: 64 },
    tinted: { label: 'Tinted Mist', rgb: '218, 230, 215', dark: false, blur: 32, opacity: 70 },
    midnight: { label: 'Midnight Glass', rgb: '17, 20, 21', dark: true, blur: 24, opacity: 74 }
  };

  // Canonical GlassForge Design System accent pairs (light + dark luminous counterparts)
  var accentMap = {
    emerald: { light: '#00652C', dark: '#79DB8D' },
    amber: { light: '#AC3400', dark: '#FFB59D' },
    berry: { light: '#97344A', dark: '#FFB2BD' },
    graphite: { light: '#2E3132', dark: '#BECABC' }
  };

  var trayBits = {
    glassforge: 1,
    wifi: 2,
    volume: 4,
    shield: 8,
    cloud: 16,
    bluetooth: 32
  };

  var appRegistry = {
    finder: {
      winEl: document.getElementById('preview-window'),
      dockEl: document.getElementById('dock-icon-finder'),
      dotEl: document.getElementById('dock-dot-finder'),
      closeBtn: document.getElementById('btn-preview-close'),
      minBtn: document.getElementById('btn-preview-minimize'),
      maxBtn: document.getElementById('btn-preview-maximize'),
      open: true,
      minimized: false,
      animating: false
    },
    terminal: {
      winEl: document.getElementById('preview-window-terminal'),
      dockEl: document.getElementById('dock-icon-terminal'),
      dotEl: document.getElementById('dock-dot-terminal'),
      closeBtn: document.getElementById('btn-preview-close-terminal'),
      minBtn: document.getElementById('btn-preview-minimize-terminal'),
      maxBtn: document.getElementById('btn-preview-maximize-terminal'),
      open: true,
      minimized: false,
      animating: false
    },
    safari: {
      winEl: document.getElementById('preview-window-safari'),
      dockEl: document.getElementById('dock-icon-safari'),
      dotEl: document.getElementById('dock-dot-safari'),
      closeBtn: document.getElementById('btn-preview-close-safari'),
      minBtn: document.getElementById('btn-preview-minimize-safari'),
      maxBtn: document.getElementById('btn-preview-maximize-safari'),
      open: false,
      minimized: false,
      animating: false
    },
    notes: {
      winEl: document.getElementById('preview-window-notes'),
      dockEl: document.getElementById('dock-icon-notes'),
      dotEl: document.getElementById('dock-dot-notes'),
      closeBtn: document.getElementById('btn-preview-close-notes'),
      minBtn: document.getElementById('btn-preview-minimize-notes'),
      maxBtn: document.getElementById('btn-preview-maximize-notes'),
      open: false,
      minimized: false,
      animating: false
    },
    settings: {
      winEl: document.getElementById('preview-window-settings'),
      dockEl: document.getElementById('dock-icon-settings'),
      dotEl: document.getElementById('dock-dot-settings'),
      closeBtn: document.getElementById('btn-preview-close-settings'),
      minBtn: document.getElementById('btn-preview-minimize-settings'),
      maxBtn: document.getElementById('btn-preview-maximize-settings'),
      open: false,
      minimized: false,
      animating: false
    },
    glassforge: {
      winEl: document.getElementById('preview-window-glassforge'),
      dockEl: document.getElementById('dock-icon-glassforge'),
      dotEl: document.getElementById('dock-dot-glassforge'),
      closeBtn: document.getElementById('btn-preview-close-glassforge'),
      minBtn: document.getElementById('btn-preview-minimize-glassforge'),
      maxBtn: document.getElementById('btn-preview-maximize-glassforge'),
      open: false,
      minimized: false,
      animating: false
    }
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

  function hiddenDockTx() {
    if (state.dockPos === 'left') return 'translateX(-76%)';
    if (state.dockPos === 'right') return 'translateX(76%)';
    return 'translateY(76%)';
  }

  function syncAppDotsAndLayout() {
    var pCC = document.getElementById('preview-control-center');
    Object.keys(appRegistry).forEach(function (key) {
      var app = appRegistry[key];
      if (!app || !app.winEl) return;
      if (app.dotEl) {
        if (app.open) app.dotEl.classList.remove('off');
        else app.dotEl.classList.add('off');
      }
      if (state.maximizedWindow === key) {
        app.winEl.classList.add('win-maximized');
      } else {
        app.winEl.classList.remove('win-maximized');
      }
      if (state.maximizedWindow) {
        if (state.maximizedWindow === key && app.open && !app.minimized) {
          app.winEl.classList.remove('hidden');
        } else {
          app.winEl.classList.add('hidden');
        }
      } else {
        if (app.open && !app.minimized) {
          app.winEl.classList.remove('hidden');
        } else {
          app.winEl.classList.add('hidden');
        }
      }
    });
    if (pCC) {
      if (!state.multiWindow && !state.maximizedWindow) {
        pCC.classList.remove('hidden');
      } else {
        pCC.classList.add('hidden');
      }
    }
    var btnS = document.getElementById('btn-mode-single');
    var btnM = document.getElementById('btn-mode-multi');
    if (btnS && btnM) {
      if (state.multiWindow) { btnM.classList.add('active'); btnS.classList.remove('active'); }
      else { btnS.classList.add('active'); btnM.classList.remove('active'); }
    }
  }

  function syncPreviewAndControls() {
    var cfg = presetConfigs[state.preset] || presetConfigs.clear;
    var isDark = state.themeMode === 'dark' || (state.themeMode === 'auto' && cfg.dark);
    var rgb = isDark ? '17, 20, 21' : cfg.rgb;
    var effOpacity = state.reduceTransparency ? Math.max(state.opacity, 88) : state.opacity;
    var alpha = (effOpacity / 100).toFixed(2);
    var bg = 'rgba(' + rgb + ', ' + alpha + ')';
    var blurCss = state.windows ? 'blur(' + state.blur + 'px)' : 'none';

    var accPair = accentMap[state.accent] || accentMap.emerald;
    document.documentElement.style.setProperty('--accent', accPair.light);
    document.documentElement.style.setProperty('--accent-dark', accPair.dark);

    // Sync all 6 preview app windows + Control Center + Menu Bar popover
    var pCC = document.getElementById('preview-control-center');
    var pPop = document.getElementById('menubar-cc-popover');
    var pDock = document.getElementById('preview-dock');
    var pDockWrap = document.getElementById('preview-dock-wrapper');
    var pDockSep = document.getElementById('preview-dock-separator');
    var pMenubar = document.getElementById('preview-menubar');

    document.querySelectorAll('.tahoe-app-window').forEach(function (win) {
      win.style.background = bg;
      win.style.backdropFilter = blurCss;
      win.style.webkitBackdropFilter = blurCss;
      win.style.borderRadius = state.radius + 'px';
      if (isDark) { win.classList.add('tahoe-glass-dark'); win.classList.remove('tahoe-glass-surface'); }
      else { win.classList.add('tahoe-glass-surface'); win.classList.remove('tahoe-glass-dark'); }
      // Preserve opacity during animation
      var key = Object.keys(appRegistry).find(function (k) { return appRegistry[k].winEl === win; });
      if (!key || (!appRegistry[key].animating && !appRegistry[key].minimized)) {
        win.style.opacity = state.windows ? '1' : '0.35';
      }
    });

    [pCC, pPop].forEach(function (el) {
      if (!el) return;
      el.style.backdropFilter = 'blur(' + state.blur + 'px)';
      el.style.webkitBackdropFilter = 'blur(' + state.blur + 'px)';
      if (el === pCC) {
        el.style.background = bg;
        el.style.borderRadius = state.radius + 'px';
      } else {
        el.style.background = isDark ? 'rgba(17, 20, 21, 0.88)' : (state.preset === 'tinted' ? 'rgba(218, 230, 215, 0.88)' : 'rgba(248, 249, 250, 0.88)');
      }
      if (isDark) { el.classList.add('tahoe-glass-dark'); el.classList.remove('tahoe-glass-surface'); }
      else { el.classList.add('tahoe-glass-surface'); el.classList.remove('tahoe-glass-dark'); }
    });

    if (pMenubar) {
      pMenubar.style.opacity = state.menubar ? '1' : '0';
      pMenubar.style.pointerEvents = state.menubar ? 'auto' : 'none';
    }

    if (pDock && pDockWrap && pDockSep) {
      pDock.style.background = bg;
      pDock.style.backdropFilter = 'blur(' + state.blur + 'px)';
      pDock.style.webkitBackdropFilter = 'blur(' + state.blur + 'px)';
      if (isDark) { pDock.classList.add('tahoe-glass-dark'); pDock.classList.remove('tahoe-glass-surface'); }
      else { pDock.classList.add('tahoe-glass-surface'); pDock.classList.remove('tahoe-glass-dark'); }

      if (!state.dock) {
        pDock.style.opacity = '0';
        pDock.style.transform = hiddenDockTx();
        pDock.style.pointerEvents = 'none';
      } else if (state.autohide && !pDockWrap.matches(':hover')) {
        pDock.style.opacity = '0.14';
        pDock.style.transform = hiddenDockTx();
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
        // Float over bottom edge whenever auto-hide is ON or dock is OFF -> ZERO empty bottom strip!
        pDockWrap.className = (state.autohide || !state.dock) ? 'dock-wrap-bottom-float' : 'dock-wrap-bottom';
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

    syncAppDotsAndLayout();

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
    setTimeout(function () { document.getElementById('btn-test-minimize').click(); }, 140);
  });

  // --- Preview Window Mode (Single vs Multi-Window) ---
  function setPreviewMode(isMulti) {
    state.multiWindow = isMulti;
    state.maximizedWindow = null;
    if (isMulti) {
      appRegistry.finder.open = true;
      appRegistry.finder.minimized = false;
      appRegistry.terminal.open = true;
      appRegistry.terminal.minimized = false;
    } else {
      Object.keys(appRegistry).forEach(function (k) {
        if (k !== 'finder') {
          appRegistry[k].open = false;
          appRegistry[k].minimized = false;
        }
      });
      appRegistry.finder.open = true;
      appRegistry.finder.minimized = false;
    }
    syncAppDotsAndLayout();
  }
  document.getElementById('btn-mode-single').addEventListener('click', function () { setPreviewMode(false); });
  document.getElementById('btn-mode-multi').addEventListener('click', function () { setPreviewMode(true); });

  // --- Dock Hover Wave Magnification + Auto-Hide ---
  var dockIcons = Array.prototype.slice.call(document.querySelectorAll('.classic-dock-icon'));
  var previewDock = document.getElementById('preview-dock');
  var previewDockWrap = document.getElementById('preview-dock-wrapper');

  dockIcons.forEach(function (icon, idx) {
    icon.addEventListener('mouseenter', function () {
      if (!state.magnify) return;
      var peak = state.waveScale / 100;
      var mid = 1 + (peak - 1) * 0.46;
      var far = 1 + (peak - 1) * 0.16;
      var lift0 = state.dockPos === 'bottom' ? 'translateY(-10px)' : (state.dockPos === 'left' ? 'translateX(8px)' : 'translateX(-8px)');
      var lift1 = state.dockPos === 'bottom' ? 'translateY(-4px)' : (state.dockPos === 'left' ? 'translateX(3px)' : 'translateX(-3px)');
      dockIcons.forEach(function (other, j) {
        var dist = Math.abs(idx - j);
        if (dist === 0) {
          other.style.transform = 'scale(' + peak.toFixed(2) + ') ' + lift0;
          other.style.zIndex = '20';
          other.style.boxShadow = '0 10px 20px -4px rgba(17, 20, 21, 0.38)';
        } else if (dist === 1) {
          other.style.transform = 'scale(' + mid.toFixed(2) + ') ' + lift1;
          other.style.zIndex = '10';
          other.style.boxShadow = '';
        } else if (dist === 2) {
          other.style.transform = 'scale(' + far.toFixed(2) + ')';
          other.style.zIndex = '5';
          other.style.boxShadow = '';
        } else {
          other.style.transform = 'scale(1)';
          other.style.zIndex = '';
          other.style.boxShadow = '';
        }
      });
    });
  });

  previewDockWrap.addEventListener('mouseleave', function () {
    dockIcons.forEach(function (o) { o.style.transform = 'scale(1)'; o.style.zIndex = ''; o.style.boxShadow = ''; });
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

  // --- Upgraded Two-Phase Magic Lamp (Genie) & Scale Preview Animation ---
  var dockPeekTimer = null;
  function peekDockForMinimize() {
    if (state.dock && state.autohide) {
      if (dockPeekTimer) clearTimeout(dockPeekTimer);
      previewDock.style.transition = 'none';
      previewDock.style.opacity = '1';
      previewDock.style.transform = 'translate(0, 0)';
      void previewDock.offsetHeight; // Force synchronous reflow before measuring target rect!
      previewDock.style.transition = '';
      dockPeekTimer = setTimeout(function () {
        if (state.dock && state.autohide && !previewDockWrap.matches(':hover')) {
          previewDock.style.opacity = '0.14';
          previewDock.style.transform = hiddenDockTx();
        }
      }, state.minimizeDuration + 340);
    }
  }

  function applyCurveEasing(p) {
    if (state.minimizeEasing === 'quartic') return p < 0.5 ? 8 * p * p * p * p : 1 - Math.pow(-2 * p + 2, 4) / 2;
    if (state.minimizeEasing === 'snappy') return 1 - Math.pow(1 - p, 3);
    return p * p * (3 - 2 * p);
  }

  var btnTestMinimizeLabel = document.getElementById('btn-test-minimize-label');

  function animateWindowMinimize(appKey, forceMinimize) {
    var app = appRegistry[appKey];
    if (!app || app.animating) return;
    var toMin = typeof forceMinimize === 'boolean' ? forceMinimize : !app.minimized;
    if (toMin === app.minimized && !toMin && !app.winEl.classList.contains('hidden')) return;

    app.animating = true;
    var winEl = app.winEl;
    var dockEl = app.dockEl;

    // Reveal Dock synchronously before measuring coordinates
    peekDockForMinimize();

    if (!toMin) {
      app.minimized = false;
      winEl.classList.remove('hidden');
      winEl.style.visibility = 'visible';
      winEl.style.clipPath = 'none';
      winEl.style.transform = 'none';
      void winEl.offsetHeight;
    }

    var winRect = winEl.getBoundingClientRect();
    var dockRect = dockEl.getBoundingClientRect();
    var dockCenterX = dockRect.left + dockRect.width / 2;
    var dockCenterY = dockRect.top + dockRect.height / 2;
    var targetXPercent = Math.max(6, Math.min(94, ((dockCenterX - winRect.left) / Math.max(1, winRect.width)) * 100));
    var anchorX = winRect.left + winRect.width * (targetXPercent / 100);
    var targetDx = dockCenterX - anchorX;
    var targetDy = dockCenterY - winRect.bottom;
    var duration = state.minimizeEffect === 'magic-lamp' ? state.minimizeDuration : Math.round(state.minimizeDuration * 0.65);
    var startTime = null;

    winEl.style.transition = 'none';
    winEl.style.willChange = 'transform, clip-path, opacity';
    winEl.style.transformOrigin = targetXPercent.toFixed(1) + '% 100%';
    winEl.style.visibility = 'visible';

    function step(ts) {
      if (!startTime) startTime = ts;
      var raw = Math.min(1, (ts - startTime) / duration);
      var p = toMin ? raw : 1 - raw;
      var ease = applyCurveEasing(p);

      if (state.minimizeEffect === 'magic-lamp') {
        var pinchPhase = Math.min(1, ease / 0.45);
        var slidePhase = Math.max(0, (ease - 0.15) / 0.85);
        var slideEase = slidePhase * slidePhase * (3 - 2 * slidePhase);
        var leftPts = [];
        var rightPts = [];
        var steps = 12;
        var neckHalf = 3.5;
        for (var i = 0; i <= steps; i++) {
          var yNorm = i / steps;
          var curve = yNorm * yNorm * (3 - 2 * yNorm);
          var squeeze = pinchPhase * (0.12 + 0.88 * curve);
          var leftX = (targetXPercent - neckHalf) * squeeze;
          var rightX = 100 - (100 - (targetXPercent + neckHalf)) * squeeze;
          var yPct = (yNorm * 100).toFixed(1);
          leftPts.push(leftX.toFixed(1) + '% ' + yPct + '%');
          rightPts.unshift(rightX.toFixed(1) + '% ' + yPct + '%');
        }
        winEl.style.clipPath = 'polygon(' + leftPts.concat(rightPts).join(', ') + ')';
        var tx = targetDx * slideEase;
        var ty = targetDy * slideEase;
        var sy = 1 - 0.88 * slideEase;
        var sx = 1 - 0.55 * slideEase;
        winEl.style.transform = 'translate(' + tx.toFixed(1) + 'px, ' + ty.toFixed(1) + 'px) scale(' + sx.toFixed(3) + ', ' + sy.toFixed(3) + ')';
        winEl.style.opacity = String((1 - 0.85 * slideEase * slideEase).toFixed(2));
      } else {
        var s = 1 - 0.88 * ease;
        var centerDx = dockCenterX - (winRect.left + winRect.width / 2);
        var centerDy = dockCenterY - (winRect.top + winRect.height / 2);
        winEl.style.transformOrigin = '50% 50%';
        winEl.style.clipPath = 'none';
        winEl.style.transform = 'translate(' + (centerDx * ease).toFixed(1) + 'px, ' + (centerDy * ease).toFixed(1) + 'px) scale(' + s.toFixed(3) + ')';
        winEl.style.opacity = String((1 - ease).toFixed(2));
      }

      if (raw < 1) {
        requestAnimationFrame(step);
      } else {
        app.minimized = toMin;
        app.animating = false;
        winEl.style.transition = '';
        winEl.style.willChange = '';
        winEl.style.transformOrigin = '';
        if (toMin) {
          winEl.style.visibility = 'hidden';
          winEl.style.clipPath = 'none';
          winEl.style.transform = 'none';
          if (state.maximizedWindow === appKey) state.maximizedWindow = null;
          syncAppDotsAndLayout();
          if (appKey === 'finder' && btnTestMinimizeLabel) btnTestMinimizeLabel.textContent = 'Restore';
          dockEl.style.transform = 'translateY(-5px) scale(1.14)';
          setTimeout(function () { dockEl.style.transform = ''; }, 180);
        } else {
          winEl.style.clipPath = 'none';
          winEl.style.transform = 'none';
          winEl.style.opacity = state.windows ? '1' : '0.35';
          syncAppDotsAndLayout();
          if (appKey === 'finder' && btnTestMinimizeLabel) btnTestMinimizeLabel.textContent = 'Minimize';
        }
      }
    }
    requestAnimationFrame(step);
  }

  function closeAppWindow(appKey) {
    var app = appRegistry[appKey];
    if (!app) return;
    app.open = false;
    app.minimized = false;
    app.animating = false;
    app.winEl.style.clipPath = 'none';
    app.winEl.style.transform = 'none';
    app.winEl.style.visibility = '';
    if (state.maximizedWindow === appKey) state.maximizedWindow = null;
    if (appKey === 'finder' && btnTestMinimizeLabel) btnTestMinimizeLabel.textContent = 'Minimize';
    syncAppDotsAndLayout();
  }

  function openOrToggleAppFromDock(appKey) {
    var app = appRegistry[appKey];
    if (!app) return;
    if (!app.open) {
      app.open = true;
      app.minimized = false;
      state.maximizedWindow = null;
      app.winEl.style.clipPath = 'none';
      app.winEl.style.transform = 'none';
      app.winEl.style.visibility = 'visible';
      app.winEl.style.opacity = state.windows ? '1' : '0.35';
      state.multiWindow = true;
      syncAppDotsAndLayout();
      if (appKey === 'finder' && btnTestMinimizeLabel) btnTestMinimizeLabel.textContent = 'Minimize';
    } else if (app.minimized) {
      state.maximizedWindow = null;
      animateWindowMinimize(appKey, false);
    } else {
      animateWindowMinimize(appKey, true);
    }
  }

  function toggleWindowMaximize(appKey) {
    state.maximizedWindow = (state.maximizedWindow === appKey) ? null : appKey;
    syncAppDotsAndLayout();
  }

  Object.keys(appRegistry).forEach(function (key) {
    var app = appRegistry[key];
    if (app.closeBtn) app.closeBtn.addEventListener('click', function () { closeAppWindow(key); });
    if (app.minBtn) app.minBtn.addEventListener('click', function () { animateWindowMinimize(key, true); });
    if (app.maxBtn) app.maxBtn.addEventListener('click', function () { toggleWindowMaximize(key); });
    if (app.dockEl) app.dockEl.addEventListener('click', function () { openOrToggleAppFromDock(key); });
  });

  document.getElementById('btn-test-minimize').addEventListener('click', function () {
    if (!appRegistry.finder.open) openOrToggleAppFromDock('finder');
    else animateWindowMinimize('finder');
  });

  // --- Interactive Preview Menu Bar, Control Center Popover & System Settings ---
  var settingsState = { wifi: true, bluetooth: true, volume: 72, muted: false, activeTab: 'wifi' };

  function syncSystemSettingsUI() {
    var mbWifi = document.getElementById('menubar-icon-wifi');
    var mbBt = document.getElementById('menubar-icon-bluetooth');
    var mbSnd = document.getElementById('menubar-icon-sound');
    if (mbWifi) mbWifi.style.opacity = settingsState.wifi ? '1' : '0.40';
    if (mbBt) mbBt.style.opacity = settingsState.bluetooth ? '1' : '0.40';
    var effVol = settingsState.muted ? 0 : settingsState.volume;
    if (mbSnd) mbSnd.style.opacity = effVol === 0 ? '0.40' : '1';

    var wLbl = settingsState.wifi ? 'Studio 6E' : 'Off';
    var bLbl = settingsState.bluetooth ? 'Connected' : 'Off';
    var sLbl = settingsState.muted ? 'Muted' : (settingsState.volume + ' %');

    ['cc-label-wifi', 'popover-label-wifi'].forEach(function (id) { var e = document.getElementById(id); if (e) e.textContent = wLbl; });
    ['cc-label-bluetooth', 'popover-label-bluetooth'].forEach(function (id) { var e = document.getElementById(id); if (e) e.textContent = bLbl; });
    ['cc-label-sound', 'popover-label-sound'].forEach(function (id) { var e = document.getElementById(id); if (e) e.textContent = sLbl; });

    var swSt = document.getElementById('settings-wifi-status');
    if (swSt) swSt.textContent = settingsState.wifi ? 'Studio 6E · 1.2 Gbps' : 'Wi-Fi Off';
    setSwitch('settings-toggle-wifi', settingsState.wifi);

    var sbSt = document.getElementById('settings-bt-status');
    if (sbSt) sbSt.textContent = settingsState.bluetooth ? 'Connected · 2 devices' : 'Bluetooth Off';
    var sbBd = document.getElementById('settings-bt-badge');
    if (sbBd) sbBd.textContent = settingsState.bluetooth ? 'Active' : 'Off';
    setSwitch('settings-toggle-bluetooth', settingsState.bluetooth);

    var ssVal = document.getElementById('settings-sound-val');
    if (ssVal) ssVal.textContent = sLbl;
    var ssMute = document.getElementById('settings-mute-label');
    if (ssMute) ssMute.textContent = settingsState.muted ? 'Unmute' : 'Mute';
  }

  var mbCcBtn = document.getElementById('menubar-btn-control-center');
  var mbCcPop = document.getElementById('menubar-cc-popover');

  function setCcPopoverOpen(isOpen) {
    if (!mbCcPop || !mbCcBtn) return;
    if (isOpen) { mbCcPop.classList.remove('hidden'); mbCcBtn.setAttribute('aria-expanded', 'true'); }
    else { mbCcPop.classList.add('hidden'); mbCcBtn.setAttribute('aria-expanded', 'false'); }
  }

  if (mbCcBtn) {
    mbCcBtn.addEventListener('click', function (e) {
      e.stopPropagation();
      setCcPopoverOpen(mbCcPop.classList.contains('hidden'));
    });
  }
  var stageEl = document.getElementById('desktop-stage');
  if (stageEl) {
    stageEl.addEventListener('click', function (e) {
      if (mbCcPop && !mbCcPop.classList.contains('hidden') && !mbCcPop.contains(e.target) && !mbCcBtn.contains(e.target)) {
        setCcPopoverOpen(false);
      }
    });
  }

  function selectSettingsTab(tabName) {
    settingsState.activeTab = tabName;
    document.querySelectorAll('.settings-tab-btn').forEach(function (btn) {
      var isSel = btn.getAttribute('data-settings-tab') === tabName;
      btn.setAttribute('aria-selected', isSel ? 'true' : 'false');
      if (isSel) btn.classList.add('active');
      else btn.classList.remove('active');
    });
    ['wifi', 'bluetooth', 'sound', 'dock'].forEach(function (p) {
      var panel = document.getElementById('settings-panel-' + p);
      if (panel) {
        if (p === tabName) panel.classList.remove('hidden');
        else panel.classList.add('hidden');
      }
    });
  }

  function openSettingsToTab(tabName) {
    setCcPopoverOpen(false);
    selectSettingsTab(tabName);
    var sApp = appRegistry.settings;
    if (!sApp.open) openOrToggleAppFromDock('settings');
    else if (sApp.minimized) { state.maximizedWindow = null; animateWindowMinimize('settings', false); }
    else { state.maximizedWindow = null; syncAppDotsAndLayout(); }
  }

  [
    ['menubar-btn-wifi', 'wifi'],
    ['menubar-btn-bluetooth', 'bluetooth'],
    ['menubar-btn-sound', 'sound'],
    ['cc-btn-wifi', 'wifi'],
    ['cc-btn-bluetooth', 'bluetooth'],
    ['cc-btn-sound', 'sound'],
    ['popover-btn-wifi', 'wifi'],
    ['popover-btn-bluetooth', 'bluetooth'],
    ['popover-btn-sound', 'sound'],
    ['popover-btn-settings', 'wifi']
  ].forEach(function (pair) {
    var el = document.getElementById(pair[0]);
    if (el) el.addEventListener('click', function () { openSettingsToTab(pair[1]); });
  });

  document.querySelectorAll('.settings-tab-btn').forEach(function (btn) {
    btn.addEventListener('click', function () { selectSettingsTab(btn.getAttribute('data-settings-tab')); });
  });

  var stWifi = document.getElementById('settings-toggle-wifi');
  if (stWifi) stWifi.addEventListener('click', function () { settingsState.wifi = !settingsState.wifi; syncSystemSettingsUI(); });
  var stBt = document.getElementById('settings-toggle-bluetooth');
  if (stBt) stBt.addEventListener('click', function () { settingsState.bluetooth = !settingsState.bluetooth; syncSystemSettingsUI(); });
  var stMute = document.getElementById('settings-toggle-mute');
  if (stMute) stMute.addEventListener('click', function () { settingsState.muted = !settingsState.muted; syncSystemSettingsUI(); });
  var stVol = document.getElementById('settings-slider-volume');
  if (stVol) stVol.addEventListener('input', function (e) {
    settingsState.volume = Number(e.target.value);
    if (settingsState.volume > 0 && settingsState.muted) settingsState.muted = false;
    syncSystemSettingsUI();
  });

  syncSystemSettingsUI();
  syncPreviewAndControls();
  postIpc({ cmd: 'init' });
})();
"##;
