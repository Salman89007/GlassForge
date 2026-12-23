pub const STUDIO_JS: &str = r##"
(function () {
  var state = {
    preset: 'clear',
    blur: 28,
    radius: 20,
    opacity: 58,
    windows: true,
    menubar: true,
    dock: true,
    clearIcons: false,
    iconStyle: 'default',
    menubarTransparent: false,
    enableSpotlight: true,
    wallpaperStyle: 0,
    controlCenterStyle: 0,
    stageManager: false,
    applyWallpaper: false,
    showSiriIcon: true,
    downloadsStackView: 0,
    dockShowLaunchpad: true,
    dockShowDownloads: true,
    applied: false,
    dockSize: 46,
    dockPos: 'bottom',
    magnify: true,
    waveScale: 150,
    autohide: false,
    minimizeEffect: 'magic-lamp',
    minimizeDuration: 440,
    minimizeEasing: 'smoothstep',
    genieMesh: 40,
    themeMode: 'light',
    accent: 'blue',
    reduceTransparency: false,
    focusMode: false,
    kawasePasses: 4,
    specularRim: 68,
    menubarBlur: 28,
    traySpacing: 10,
    trayMask: 15,
    trayMonochrome: true,
    trayCollapse: true,
    displayBrightness: 88,
    dwmHookMask: 15,
    dockHookMask: 15,
    menubarHookMask: 15,
    resolution: '1920×1080',
    multiWindow: true,
    maximizedWindow: null,
    activeView: 'workbench',
    spotTab: 'apps'
  };

  var presetConfigs = {
    clear: { label: 'Clear Glass', rgb: '246, 250, 255', dark: false, blur: 28, opacity: 58 },
    tinted: { label: 'Tinted Mist', rgb: '224, 238, 250', dark: false, blur: 32, opacity: 68 },
    midnight: { label: 'Midnight Glass', rgb: '18, 22, 28', dark: true, blur: 24, opacity: 72 }
  };

  var accentMap = {
    blue: { light: '#007AFF', container: '#0062CC', dark: '#409CFF', soft: '#E4F0FF', rgb: '0, 122, 255' },
    emerald: { light: '#007D3E', container: '#005F2E', dark: '#30D158', soft: '#DFF5E7', rgb: '0, 125, 62' },
    purple: { light: '#AF52DE', container: '#8E38BA', dark: '#BF5AF2', soft: '#F4E5FC', rgb: '175, 82, 222' },
    pink: { light: '#FF2D55', container: '#D61E41', dark: '#FF375F', soft: '#FFE3E9', rgb: '255, 45, 85' },
    amber: { light: '#FF7A00', container: '#D96600', dark: '#FF9F0A', soft: '#FFF0DF', rgb: '255, 122, 0' },
    graphite: { light: '#636366', container: '#48484A', dark: '#98989D', soft: '#ECECEF', rgb: '99, 99, 102' }
  };

  var trayBits = { glassforge: 1, wifi: 2, volume: 4, shield: 8, cloud: 16, bluetooth: 32 };

  var appRegistry = {
    finder: {
      winEl: document.getElementById('preview-window'),
      dockEl: document.getElementById('dock-icon-finder'),
      dotEl: document.getElementById('dock-dot-finder'),
      closeBtn: document.getElementById('btn-preview-close'),
      minBtn: document.getElementById('btn-preview-minimize'),
      maxBtn: document.getElementById('btn-preview-maximize'),
      title: 'Finder',
      open: true, minimized: false, animating: false
    },
    safari: {
      winEl: document.getElementById('preview-window-safari'),
      dockEl: document.getElementById('dock-icon-safari'),
      dotEl: document.getElementById('dock-dot-safari'),
      closeBtn: document.getElementById('btn-preview-close-safari'),
      minBtn: document.getElementById('btn-preview-minimize-safari'),
      maxBtn: document.getElementById('btn-preview-maximize-safari'),
      title: 'Safari',
      open: true, minimized: false, animating: false
    },
    terminal: {
      winEl: document.getElementById('preview-window-terminal'),
      dockEl: document.getElementById('dock-icon-terminal'),
      dotEl: document.getElementById('dock-dot-terminal'),
      closeBtn: document.getElementById('btn-preview-close-terminal'),
      minBtn: document.getElementById('btn-preview-minimize-terminal'),
      maxBtn: document.getElementById('btn-preview-maximize-terminal'),
      title: 'Terminal',
      open: false, minimized: false, animating: false
    },
    notes: {
      winEl: document.getElementById('preview-window-notes'),
      dockEl: document.getElementById('dock-icon-notes'),
      dotEl: document.getElementById('dock-dot-notes'),
      closeBtn: document.getElementById('btn-preview-close-notes'),
      minBtn: document.getElementById('btn-preview-minimize-notes'),
      maxBtn: document.getElementById('btn-preview-maximize-notes'),
      title: 'Notes',
      open: false, minimized: false, animating: false
    },
    settings: {
      winEl: document.getElementById('preview-window-settings'),
      dockEl: document.getElementById('dock-icon-settings'),
      dotEl: document.getElementById('dock-dot-settings'),
      closeBtn: document.getElementById('btn-preview-close-settings'),
      minBtn: document.getElementById('btn-preview-minimize-settings'),
      maxBtn: document.getElementById('btn-preview-maximize-settings'),
      title: 'System Settings',
      open: false, minimized: false, animating: false
    },
    glassforge: {
      winEl: document.getElementById('preview-window-glassforge'),
      dockEl: document.getElementById('dock-icon-glassforge'),
      dotEl: document.getElementById('dock-dot-glassforge'),
      closeBtn: document.getElementById('btn-preview-close-glassforge'),
      minBtn: document.getElementById('btn-preview-minimize-glassforge'),
      maxBtn: document.getElementById('btn-preview-maximize-glassforge'),
      title: 'GlassForge',
      open: false, minimized: false, animating: false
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
      clearIcons: state.iconStyle === 'clear',
      iconStyle: state.iconStyle,
      menubarTransparent: state.menubarTransparent,
      enableSpotlight: state.enableSpotlight,
      wallpaperStyle: state.wallpaperStyle,
      controlCenterStyle: state.controlCenterStyle,
      stageManager: state.stageManager,
      applyWallpaper: state.applyWallpaper,
      showSiriIcon: state.showSiriIcon,
      downloadsStackView: state.downloadsStackView,
      dockShowLaunchpad: state.dockShowLaunchpad,
      dockShowDownloads: state.dockShowDownloads,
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

  // Live macOS Tahoe 26 Date & Time Clock (`Thu Jun 12  2:56 PM`)
  function updateClocks() {
    var now = new Date();
    var days = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
    var mons = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
    var h = now.getHours();
    var ampm = h >= 12 ? 'PM' : 'AM';
    h = h % 12 || 12;
    var m = String(now.getMinutes()).padStart(2, '0');
    var str = days[now.getDay()] + ' ' + mons[now.getMonth()] + ' ' + now.getDate() + '  ' + h + ':' + m + ' ' + ampm;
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
      if (el.getAttribute(attr) === String(val)) el.classList.add('active');
      else el.classList.remove('active');
    });
  }

  function hiddenDockTx() {
    if (state.dockPos === 'left') return 'translateX(-82%)';
    if (state.dockPos === 'right') return 'translateX(82%)';
    return 'translateY(82%)';
  }

  function syncAppDotsAndLayout() {
    var winArea = document.getElementById('preview-windows-area');
    var anyOpen = false;
    var activeTitle = 'Finder';
    Object.keys(appRegistry).forEach(function (key) {
      var app = appRegistry[key];
      if (!app || !app.winEl) return;
      if (app.dotEl) {
        if (app.open) app.dotEl.classList.remove('off');
        else app.dotEl.classList.add('off');
      }
      if (state.maximizedWindow === key) app.winEl.classList.add('win-maximized');
      else app.winEl.classList.remove('win-maximized');

      var visible = state.maximizedWindow
        ? (state.maximizedWindow === key && app.open && !app.minimized)
        : (app.open && !app.minimized);
      if (visible) {
        app.winEl.classList.remove('hidden');
        anyOpen = true;
        activeTitle = app.title;
      } else {
        app.winEl.classList.add('hidden');
      }
    });
    var appBtn = document.getElementById('menubar-btn-app');
    if (appBtn) appBtn.textContent = anyOpen ? activeTitle : 'Finder';

    if (winArea) {
      if (state.autohide || !state.dock || state.dockPos !== 'bottom') winArea.classList.add('full-bottom');
      else winArea.classList.remove('full-bottom');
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
    var rgb = isDark ? '18, 22, 28' : cfg.rgb;
    var effOpacity = state.reduceTransparency ? Math.max(state.opacity, 88) : state.opacity;
    var alpha = (effOpacity / 100).toFixed(2);
    var bg = 'rgba(' + rgb + ', ' + alpha + ')';
    var blurCss = state.windows ? 'blur(' + state.blur + 'px) saturate(1.35)' : 'none';

    var acc = accentMap[state.accent] || accentMap.blue;
    document.documentElement.style.setProperty('--accent', acc.light);
    document.documentElement.style.setProperty('--primary', acc.light);
    document.documentElement.style.setProperty('--primary-container', acc.container);
    document.documentElement.style.setProperty('--accent-dark', acc.dark);
    document.documentElement.style.setProperty('--accent-soft', acc.soft);
    document.documentElement.style.setProperty('--accent-rgb', acc.rgb);

    // Wallpapers (0 = macOS Warm Mesh, 1 = Tahoe Wave, 2 = Alpine)
    var wpSrc = state.wallpaperStyle === 2 ? '/wallpaper.png' : (state.wallpaperStyle === 1 ? '/tahoe-wave.jpg' : '/macos-mesh.jpg');
    ['stage-wallpaper-img', 'tray-wallpaper-img'].forEach(function (id) {
      var img = document.getElementById(id);
      if (img && img.getAttribute('src') !== wpSrc) img.setAttribute('src', wpSrc);
    });
    var bwMesh = document.getElementById('btn-wp-mesh');
    var bwWave = document.getElementById('btn-wp-wave');
    var bwAlp = document.getElementById('btn-wp-alpine');
    [bwMesh, bwWave, bwAlp].forEach(function (b, idx) {
      if (!b) return;
      if (state.wallpaperStyle === idx) b.classList.add('active');
      else b.classList.remove('active');
    });
    var mccPanel = document.getElementById('preview-macos-cc');
    if (mccPanel) {
      if (isDark) mccPanel.classList.add('dark-mode');
      else mccPanel.classList.remove('dark-mode');
    }
    var smStrip = document.getElementById('preview-stage-strip');
    if (smStrip) {
      if (state.stageManager) smStrip.classList.remove('hidden');
      else smStrip.classList.add('hidden');
    }
    var mccStage = document.getElementById('mcc-stage');
    if (mccStage) {
      if (state.stageManager) mccStage.classList.add('active');
      else mccStage.classList.remove('active');
    }
    var mccPreset = document.getElementById('mcc-preset-sub');
    if (mccPreset) mccPreset.textContent = cfg.label;
    var mccFocusB = document.getElementById('mcc-focus-badge');
    var mccFocusS = document.getElementById('mcc-focus-sub');
    if (mccFocusB && mccFocusS) {
      if (state.focusMode) { mccFocusB.className = 'mcc-badge purple'; mccFocusS.textContent = 'Active'; }
      else { mccFocusB.className = 'mcc-badge off'; mccFocusS.textContent = 'Off'; }
    }

    // Sync all 6 Tahoe app windows & float menus
    document.querySelectorAll('.tahoe-app-window').forEach(function (win) {
      win.style.background = bg;
      win.style.backdropFilter = blurCss;
      win.style.webkitBackdropFilter = blurCss;
      win.style.borderRadius = state.radius + 'px';
      if (isDark) { win.classList.add('tahoe-glass-dark'); win.classList.remove('tahoe-glass-surface'); }
      else { win.classList.add('tahoe-glass-surface'); win.classList.remove('tahoe-glass-dark'); }
      var key = Object.keys(appRegistry).find(function (k) { return appRegistry[k].winEl === win; });
      if (!key || (!appRegistry[key].animating && !appRegistry[key].minimized)) {
        win.style.opacity = state.windows ? '1' : '0.35';
      }
    });

    ['preview-apple-menu', 'preview-wifi-popover'].forEach(function (id) {
      var el = document.getElementById(id);
      if (!el) return;
      el.style.background = isDark ? 'rgba(22, 27, 36, 0.84)' : 'rgba(246, 250, 255, 0.84)';
      if (isDark) { el.classList.add('tahoe-glass-dark'); el.classList.remove('tahoe-glass-surface'); }
      else { el.classList.add('tahoe-glass-surface'); el.classList.remove('tahoe-glass-dark'); }
    });

    // Transparent borderless Tahoe 26 Menu Bar vs Frosted
    var pMenubar = document.getElementById('preview-menubar');
    if (pMenubar) {
      pMenubar.style.opacity = state.menubar ? '1' : '0';
      pMenubar.style.pointerEvents = state.menubar ? 'auto' : 'none';
      pMenubar.classList.remove('frosted', 'frosted-dark');
      if (!state.menubarTransparent || state.reduceTransparency) {
        pMenubar.classList.add(isDark ? 'frosted-dark' : 'frosted');
      }
    }
    var spotBtn = document.getElementById('menubar-btn-spotlight');
    if (spotBtn) {
      if (state.enableSpotlight) spotBtn.classList.remove('hidden');
      else spotBtn.classList.add('hidden');
    }

    // Desktop Widgets adapt to 4 Icon Styles (`frame_15`, `t_240.0s`, `t_250.0s`)
    var widgets = document.getElementById('desktop-widgets');
    if (widgets) {
      widgets.className = 'desktop-widgets style-' + state.iconStyle;
    }

    // Tahoe 26 Liquid Glass Dock
    var pDock = document.getElementById('preview-dock');
    var pDockWrap = document.getElementById('preview-dock-wrapper');
    var pDockSep = document.getElementById('preview-dock-separator');
    if (pDock && pDockWrap && pDockSep) {
      pDock.style.backdropFilter = 'blur(' + state.blur + 'px) saturate(1.45)';
      pDock.style.webkitBackdropFilter = 'blur(' + state.blur + 'px) saturate(1.45)';
      if (isDark) { pDock.classList.add('tahoe-glass-dark'); pDock.classList.remove('tahoe-glass-surface'); }
      else { pDock.classList.add('tahoe-glass-surface'); pDock.classList.remove('tahoe-glass-dark'); }

      if (!state.dock) {
        pDock.style.opacity = '0';
        pDock.style.transform = hiddenDockTx();
        pDock.style.pointerEvents = 'none';
      } else if (state.autohide && !pDockWrap.matches(':hover')) {
        pDock.style.opacity = '0.16';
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
        pDockWrap.className = 'dock-wrap-bottom-float';
        pDock.classList.remove('vertical');
        pDockSep.className = 'dock-sep-v';
      }
    }

    document.querySelectorAll('.classic-dock-icon').forEach(function (ic) {
      ic.style.width = state.dockSize + 'px';
      ic.style.height = state.dockSize + 'px';
      ic.classList.remove('style-default', 'style-dark', 'style-clear', 'style-tinted');
      ic.classList.add('style-' + state.iconStyle);
    });

    syncAppDotsAndLayout();

    // Sliders & readouts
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
    document.getElementById('preview-meta').textContent = state.resolution + ' · ' + cfg.label + ' · ' + state.blur + ' px';

    // Modular Control Center readouts
    var ccBlur = document.getElementById('cc-slider-blur');
    if (ccBlur) ccBlur.value = state.blur;
    var ccBlurV = document.getElementById('cc-val-blur');
    if (ccBlurV) ccBlurV.textContent = state.blur + ' px';
    var ccOp = document.getElementById('cc-slider-opacity');
    if (ccOp) ccOp.value = state.opacity;
    var ccOpV = document.getElementById('cc-val-opacity');
    if (ccOpV) ccOpV.textContent = effOpacity + ' %';
    ['cc-preset-name', 'qt-preset-name'].forEach(function (id) {
      var e = document.getElementById(id);
      if (e) e.textContent = cfg.label;
    });

    var ccFocus = document.getElementById('cc-pill-focus');
    var ccFocusLbl = document.getElementById('cc-label-focus');
    if (ccFocus && ccFocusLbl) {
      if (state.focusMode) { ccFocus.classList.add('active-tint'); ccFocusLbl.textContent = 'Active'; }
      else { ccFocus.classList.remove('active-tint'); ccFocusLbl.textContent = 'Off'; }
    }
    var ccGlass = document.getElementById('cc-orb-glass');
    if (ccGlass) {
      if (state.windows) ccGlass.classList.add('white-active');
      else ccGlass.classList.remove('white-active');
    }
    var ccDock = document.getElementById('cc-orb-dock');
    if (ccDock) {
      if (state.dock) ccDock.classList.add('active-tint');
      else ccDock.classList.remove('active-tint');
    }
    var ccMb = document.getElementById('cc-orb-mb');
    if (ccMb) {
      if (state.menubarTransparent) ccMb.classList.add('active-tint');
      else ccMb.classList.remove('active-tint');
    }

    var sStyle = document.getElementById('settings-icon-style-val');
    if (sStyle) sStyle.textContent = state.iconStyle.charAt(0).toUpperCase() + state.iconStyle.slice(1);
    var sMb = document.getElementById('settings-mb-mode-val');
    if (sMb) sMb.textContent = state.menubarTransparent ? 'Tahoe Clear' : 'Frosted';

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
    setSwitch('switch-spotlight', state.enableSpotlight);
    setSwitch('switch-magnify', state.magnify);
    setSwitch('switch-autohide', state.autohide);
    setSwitch('switch-stage-manager', state.stageManager);
    setSwitch('switch-apply-wallpaper', state.applyWallpaper);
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
    setActiveByAttr('.icon-style-btn', 'data-icon-style', state.iconStyle);
    setActiveByAttr('.mb-trans-btn', 'data-mb-trans', state.menubarTransparent ? 'true' : 'false');
    setActiveByAttr('.cc-style-btn', 'data-cc-style', String(state.controlCenterStyle));
    setActiveByAttr('.stack-view-btn', 'data-stack-view', String(state.downloadsStackView));

    // Sync Tray switches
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
    if (trayStrip) trayStrip.style.gap = Math.max(2, Math.round(state.traySpacing * 0.45)) + 'px';

    syncQtPill('qt-glass', state.windows, 'Active');
    syncQtOrb('qt-dock', state.dock);
    syncQtOrb('qt-menubar', state.menubar);
    syncQtPill('qt-focus', state.focusMode, 'On');

    syncMaskSwitches('dwm', state.dwmHookMask, 'dwm-active-hooks-count');
    syncMaskSwitches('dock', state.dockHookMask, 'dock-active-hooks-count');
    syncMaskSwitches('menubar', state.menubarHookMask, 'menubar-active-hooks-count');
  }

  function syncQtPill(id, on, onLabel) {
    var el = document.getElementById(id);
    if (!el) return;
    el.setAttribute('aria-pressed', on ? 'true' : 'false');
    if (on) el.classList.add('active-tint');
    else el.classList.remove('active-tint');
    var sub = el.querySelector('.qt-sub');
    if (sub) sub.textContent = on ? onLabel : 'Off';
  }

  function syncQtOrb(id, on) {
    var el = document.getElementById(id);
    if (!el) return;
    el.setAttribute('aria-pressed', on ? 'true' : 'false');
    if (on) el.classList.add('white-active');
    else el.classList.remove('white-active');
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
    if (payload.openView) window.__glassforgeNav(payload.openView);

    if (payload.config) {
      var c = payload.config;
      state.preset = c.preset || 'clear';
      state.blur = c.blur;
      state.radius = c.radius;
      state.opacity = c.opacity;
      state.windows = !!c.windows;
      state.menubar = !!c.menubar;
      state.dock = !!c.dock;
      state.iconStyle = c.iconStyle || (c.clearIcons ? 'clear' : 'default');
      state.clearIcons = state.iconStyle === 'clear';
      state.menubarTransparent = !!c.menubarTransparent;
      state.enableSpotlight = c.enableSpotlight !== false;
      state.wallpaperStyle = Number(c.wallpaperStyle || 0);
      state.controlCenterStyle = Number(c.controlCenterStyle || 0);
      state.stageManager = !!c.stageManager;
      state.applyWallpaper = !!c.applyWallpaper;
      state.showSiriIcon = c.showSiriIcon !== false;
      state.downloadsStackView = Number(c.downloadsStackView || 0);
      state.dockShowLaunchpad = c.dockShowLaunchpad !== false;
      state.dockShowDownloads = c.dockShowDownloads !== false;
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
      state.accent = c.accent || 'blue';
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
      if (daemonPid) daemonPid.textContent = 'PID ' + t.daemon_pid + ' · ' + t.daemon_mem_mb.toFixed(1) + ' MB · ABI v4';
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
        if (el) el.textContent = Math.max(1.4, (t.daemon_mem_mb * [0.34, 0.24, 0.16][idx])).toFixed(1) + ' MB';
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
          if (d.active) { badge.className = 'status-badge'; stText.textContent = 'Injected · ' + d.latency_ms.toFixed(1) + ' ms'; }
          else { badge.className = 'status-badge ejected'; stText.textContent = 'Ejected · Native Win11'; }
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
        btnApplyLabel.textContent = 'macOS Glass Active';
        btnInjectLabel.textContent = 'Re-inject DLLs';
        masterText.textContent = t.active_count + '/' + t.total_count + ' DLLs Active · ' + t.total_latency_ms.toFixed(1) + ' ms';
      } else if (payload.restored) {
        masterBadge.className = 'status-badge';
        btnApplyLabel.textContent = 'Apply macOS Glass';
        btnInjectLabel.textContent = 'Inject DLLs';
        masterText.textContent = 'Win11 Shell Restored';
      } else {
        masterBadge.className = 'status-badge';
        btnApplyLabel.textContent = 'Apply macOS Glass';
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

  // --- Control Bindings ---
  function applyPreset(key) {
    state.preset = key;
    var cfg = presetConfigs[key];
    state.blur = cfg.blur;
    state.opacity = cfg.opacity;
    state.themeMode = cfg.dark ? 'dark' : 'light';
    syncPreviewAndControls();
    pushConfig();
  }

  document.querySelectorAll('.preset-card').forEach(function (card) {
    function pick() { applyPreset(card.getAttribute('data-preset')); }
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
  bindBoolSwitch('switch-spotlight', 'enableSpotlight');
  bindBoolSwitch('switch-magnify', 'magnify');
  bindBoolSwitch('switch-autohide', 'autohide');
  bindBoolSwitch('switch-stage-manager', 'stageManager');
  bindBoolSwitch('switch-apply-wallpaper', 'applyWallpaper');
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
  bindNumSlider('cc-slider-blur', 'blur');
  bindNumSlider('cc-slider-opacity', 'opacity');

  function bindSeg(selector, attr, prop) {
    document.querySelectorAll(selector).forEach(function (btn) {
      btn.addEventListener('click', function () {
        state[prop] = btn.getAttribute(attr);
        if (prop === 'iconStyle') state.clearIcons = (state.iconStyle === 'clear');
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
  bindSeg('.icon-style-btn', 'data-icon-style', 'iconStyle');

  document.querySelectorAll('.mb-trans-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      state.menubarTransparent = btn.getAttribute('data-mb-trans') === 'true';
      syncPreviewAndControls();
      pushConfig();
    });
  });

  document.querySelectorAll('.cc-style-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      state.controlCenterStyle = Number(btn.getAttribute('data-cc-style'));
      syncPreviewAndControls();
      pushConfig();
    });
  });

  document.querySelectorAll('.stack-view-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      state.downloadsStackView = Number(btn.getAttribute('data-stack-view'));
      syncPreviewAndControls();
      pushConfig();
    });
  });

  document.getElementById('btn-wp-mesh').addEventListener('click', function () {
    state.wallpaperStyle = 0; syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('btn-wp-wave').addEventListener('click', function () {
    state.wallpaperStyle = 1; syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('btn-wp-alpine').addEventListener('click', function () {
    state.wallpaperStyle = 2; syncPreviewAndControls(); pushConfig();
  });

  document.querySelectorAll('.qt-preset-btn').forEach(function (btn) {
    btn.addEventListener('click', function () { applyPreset(btn.getAttribute('data-qt-preset')); });
  });

  document.querySelectorAll('.tray-switch').forEach(function (sw) {
    sw.addEventListener('click', function () {
      var key = sw.getAttribute('data-tray-id');
      state.trayMask ^= (trayBits[key] || 0);
      syncPreviewAndControls();
      pushConfig();
    });
  });

  var qtMap = { 'qt-glass': 'windows', 'qt-dock': 'dock', 'qt-menubar': 'menubar', 'qt-focus': 'focusMode' };
  Object.keys(qtMap).forEach(function (id) {
    var el = document.getElementById(id);
    if (!el) return;
    el.addEventListener('click', function () {
      state[qtMap[id]] = !state[qtMap[id]];
      syncPreviewAndControls();
      pushConfig();
    });
  });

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
  document.getElementById('btn-open-launchpad').addEventListener('click', function () {
    if (state.applied) postIpc({ cmd: 'toggle_launchpad' });
    togglePreviewLaunchpad();
  });
  document.getElementById('btn-open-spotlight').addEventListener('click', function () {
    if (state.applied) postIpc({ cmd: 'toggle_spotlight' });
    togglePreviewSpotlight();
  });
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

  // --- Preview Window Mode (Desktop vs Windows) ---
  function setPreviewMode(isMulti) {
    state.multiWindow = isMulti;
    state.maximizedWindow = null;
    if (isMulti) {
      appRegistry.finder.open = true; appRegistry.finder.minimized = false;
      appRegistry.safari.open = true; appRegistry.safari.minimized = false;
    } else {
      Object.keys(appRegistry).forEach(function (k) { appRegistry[k].open = false; appRegistry[k].minimized = false; });
    }
    syncAppDotsAndLayout();
  }
  document.getElementById('btn-mode-single').addEventListener('click', function () { setPreviewMode(false); });
  document.getElementById('btn-mode-multi').addEventListener('click', function () { setPreviewMode(true); });

  // --- Authentic macOS Tahoe 26 Dock Dynamic Widening + Unclipped Hover Wave Magnification ---
  var dockSlots = Array.prototype.slice.call(document.querySelectorAll('.dock-slot-btn'));
  var previewDock = document.getElementById('preview-dock');
  var previewDockWrap = document.getElementById('preview-dock-wrapper');

  dockSlots.forEach(function (slot, idx) {
    slot.addEventListener('mouseenter', function () {
      if (!state.magnify) return;
      var peak = state.waveScale / 100;
      var mid = 1 + (peak - 1) * 0.48;
      var far = 1 + (peak - 1) * 0.18;
      var isHoriz = state.dockPos === 'bottom';
      var lift0 = isHoriz ? 'translateY(-13px)' : (state.dockPos === 'left' ? 'translateX(10px)' : 'translateX(-10px)');
      var lift1 = isHoriz ? 'translateY(-6px)' : (state.dockPos === 'left' ? 'translateX(4px)' : 'translateX(-4px)');
      dockSlots.forEach(function (otherSlot, j) {
        var icon = otherSlot.querySelector('.classic-dock-icon');
        if (!icon) return;
        var dist = Math.abs(idx - j);
        var spread = isHoriz ? '0 7px' : '7px 0';
        var spreadMid = isHoriz ? '0 3px' : '3px 0';
        if (dist === 0) {
          icon.style.transform = 'scale(' + peak.toFixed(2) + ') ' + lift0;
          otherSlot.style.zIndex = '20';
          otherSlot.style.margin = spread;
        } else if (dist === 1) {
          icon.style.transform = 'scale(' + mid.toFixed(2) + ') ' + lift1;
          otherSlot.style.zIndex = '10';
          otherSlot.style.margin = spreadMid;
        } else if (dist === 2) {
          icon.style.transform = 'scale(' + far.toFixed(2) + ')';
          otherSlot.style.zIndex = '5';
          otherSlot.style.margin = '0';
        } else {
          icon.style.transform = 'scale(1)';
          otherSlot.style.zIndex = '';
          otherSlot.style.margin = '0';
        }
      });
    });
  });

  previewDockWrap.addEventListener('mouseleave', function () {
    dockSlots.forEach(function (slot) {
      var icon = slot.querySelector('.classic-dock-icon');
      if (icon) icon.style.transform = 'scale(1)';
      slot.style.zIndex = '';
      slot.style.margin = '0';
    });
    if (state.dock && state.autohide) {
      previewDock.style.opacity = '0.16';
      previewDock.style.transform = hiddenDockTx();
    }
  });
  previewDockWrap.addEventListener('mouseenter', function () {
    if (state.dock && state.autohide) {
      previewDock.style.opacity = '1';
      previewDock.style.transform = 'translate(0, 0)';
    }
  });

  // --- Silky Two-Phase Magic Lamp (Genie) & Scale Preview Animation ---
  var dockPeekTimer = null;
  function peekDockForMinimize() {
    if (state.dock && state.autohide) {
      if (dockPeekTimer) clearTimeout(dockPeekTimer);
      previewDock.style.transition = 'none';
      previewDock.style.opacity = '1';
      previewDock.style.transform = 'translate(0, 0)';
      void previewDock.offsetHeight;
      previewDock.style.transition = '';
      dockPeekTimer = setTimeout(function () {
        if (state.dock && state.autohide && !previewDockWrap.matches(':hover')) {
          previewDock.style.opacity = '0.16';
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
        var pinchPhase = Math.min(1, ease / 0.40);
        var slidePhase = Math.max(0, (ease - 0.16) / 0.84);
        var slideEase = slidePhase * slidePhase * (3 - 2 * slidePhase);
        var leftPts = [];
        var rightPts = [];
        var steps = 14;
        var neckHalf = 3.2;
        for (var i = 0; i <= steps; i++) {
          var yNorm = i / steps;
          var curve = yNorm * yNorm * (3 - 2 * yNorm);
          var squeeze = pinchPhase * (0.10 + 0.90 * curve);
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
        var sx = 1 - 0.56 * slideEase;
        winEl.style.transform = 'translate(' + tx.toFixed(1) + 'px, ' + ty.toFixed(1) + 'px) scale(' + sx.toFixed(3) + ', ' + sy.toFixed(3) + ')';
        winEl.style.opacity = String((1 - 0.84 * slideEase * slideEase).toFixed(2));
      } else {
        var s = 1 - 0.88 * ease;
        var centerDx = dockCenterX - (winRect.left + winRect.width / 2);
        var centerDy = dockCenterY - (winRect.top + winRect.height / 2);
        winEl.style.transformOrigin = '50% 50%';
        winEl.style.clipPath = 'none';
        winEl.style.transform = 'translate(' + (centerDx * ease).toFixed(1) + 'px, ' + (centerDy * ease).toFixed(1) + 'px) scale(' + s.toFixed(3) + ')';
        winEl.style.opacity = String((1 - ease).toFixed(2));
      }

      if (raw < 1) requestAnimationFrame(step);
      else {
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
        } else {
          winEl.style.clipPath = 'none';
          winEl.style.transform = 'none';
          winEl.style.opacity = state.windows ? '1' : '0.35';
          syncAppDotsAndLayout();
          if (appKey === 'finder' && btnTestMinimizeLabel) btnTestMinimizeLabel.textContent = 'Test';
        }
      }
    }
    requestAnimationFrame(step);
  }

  function closeAppWindow(appKey) {
    var app = appRegistry[appKey];
    if (!app) return;
    app.open = false; app.minimized = false; app.animating = false;
    app.winEl.style.clipPath = 'none'; app.winEl.style.transform = 'none'; app.winEl.style.visibility = '';
    if (state.maximizedWindow === appKey) state.maximizedWindow = null;
    syncAppDotsAndLayout();
  }

  function openOrToggleAppFromDock(appKey) {
    var app = appRegistry[appKey];
    if (!app) return;
    if (!app.open) {
      // macOS Dock launch bounce animation!
      if (app.dockEl) {
        app.dockEl.classList.remove('bouncing');
        void app.dockEl.offsetWidth;
        app.dockEl.classList.add('bouncing');
        setTimeout(function () { app.dockEl.classList.remove('bouncing'); }, 740);
      }
      app.open = true; app.minimized = false; state.maximizedWindow = null;
      app.winEl.style.clipPath = 'none'; app.winEl.style.transform = 'none';
      app.winEl.style.visibility = 'visible'; app.winEl.style.opacity = state.windows ? '1' : '0.35';
      state.multiWindow = true;
      syncAppDotsAndLayout();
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

  // --- Interactive Preview Popovers (Apple Menu, Wi-Fi, Control Center, Notification Center, Launchpad, Fan Stack, Spotlight) ---
  var elAppleMenu = document.getElementById('preview-apple-menu');
  var elWifiPop = document.getElementById('preview-wifi-popover');
  var elCcPop = document.getElementById('menubar-cc-popover');
  var elMacCcPop = document.getElementById('preview-macos-cc');
  var elNcDrawer = document.getElementById('preview-nc-drawer');
  var elLaunchpad = document.getElementById('preview-launchpad');
  var elFanStack = document.getElementById('preview-fan-stack');
  var elSpot = document.getElementById('preview-spotlight');

  function closeAllStagePopovers() {
    [elAppleMenu, elWifiPop, elCcPop, elMacCcPop, elNcDrawer, elLaunchpad, elFanStack, elSpot].forEach(function (el) {
      if (el) el.classList.add('hidden');
    });
    ['menubar-btn-apple', 'menubar-btn-wifi', 'menubar-btn-control-center', 'menubar-btn-spotlight', 'menubar-btn-clock', 'menubar-btn-siri'].forEach(function (id) {
      var b = document.getElementById(id);
      if (b) b.classList.remove('open');
    });
  }

  function togglePopover(popEl, btnEl) {
    if (!popEl) return;
    var wasHidden = popEl.classList.contains('hidden');
    closeAllStagePopovers();
    if (wasHidden) {
      popEl.classList.remove('hidden');
      if (btnEl) btnEl.classList.add('open');
    }
  }

  function renderPreviewLaunchpad() {
    var grid = document.getElementById('preview-lp-grid');
    var inp = document.getElementById('preview-lp-search');
    if (!grid) return;
    var q = (inp ? inp.value : '').trim().toLowerCase();
    var apps = [
      { name: 'Finder', cls: 'd-finder', sym: '😊', key: 'finder' },
      { name: 'Safari', cls: 'd-safari', sym: '🧭', key: 'safari' },
      { name: 'Terminal', cls: 'd-term', sym: '>_', key: 'terminal' },
      { name: 'Notes', cls: 'd-notes', sym: '📝', key: 'notes' },
      { name: 'Settings', cls: 'd-settings', sym: '⚙', key: 'settings' },
      { name: 'GlassForge', cls: 'd-glassforge', sym: '◈', key: 'glassforge' },
      { name: 'Downloads', cls: 'd-downloads', sym: '↓', key: 'finder' },
      { name: 'Music', cls: 'd-safari', sym: '♫', key: 'safari' },
      { name: 'Calendar', cls: 'd-notes', sym: '15', key: 'notes' },
      { name: 'Photos', cls: 'd-finder', sym: '✿', key: 'finder' },
      { name: 'Maps', cls: 'd-downloads', sym: '◎', key: 'safari' },
      { name: 'App Store', cls: 'd-glassforge', sym: 'A', key: 'settings' }
    ].filter(function (a) { return !q || a.name.toLowerCase().indexOf(q) !== -1; });
    grid.innerHTML = '';
    apps.forEach(function (a) {
      var b = document.createElement('button');
      b.type = 'button';
      b.className = 'lp-tile';
      b.innerHTML = '<span class="classic-dock-icon ' + a.cls + '" style="width:42px;height:42px;font-size:15px;">' + a.sym + '</span><span>' + a.name + '</span>';
      b.addEventListener('click', function (e) {
        e.stopPropagation();
        closeAllStagePopovers();
        openOrToggleAppFromDock(a.key);
      });
      grid.appendChild(b);
    });
  }

  function togglePreviewLaunchpad() {
    var wasHidden = elLaunchpad && elLaunchpad.classList.contains('hidden');
    closeAllStagePopovers();
    if (wasHidden && elLaunchpad) {
      elLaunchpad.classList.remove('hidden');
      renderPreviewLaunchpad();
      var inp = document.getElementById('preview-lp-search');
      if (inp) { inp.value = ''; inp.focus(); }
    }
  }
  var lpInp = document.getElementById('preview-lp-search');
  if (lpInp) lpInp.addEventListener('input', renderPreviewLaunchpad);
  if (elLaunchpad) elLaunchpad.addEventListener('click', function (e) {
    if (e.target === elLaunchpad) closeAllStagePopovers();
  });

  document.getElementById('menubar-btn-apple').addEventListener('click', function (e) {
    e.stopPropagation();
    togglePopover(elAppleMenu, this);
  });
  document.getElementById('menubar-btn-wifi').addEventListener('click', function (e) {
    e.stopPropagation();
    togglePopover(elWifiPop, this);
  });
  document.getElementById('menubar-btn-control-center').addEventListener('click', function (e) {
    e.stopPropagation();
    togglePopover(state.controlCenterStyle === 1 ? elCcPop : elMacCcPop, this);
  });
  var mbClockBtn = document.getElementById('menubar-btn-clock');
  if (mbClockBtn) mbClockBtn.addEventListener('click', function (e) {
    e.stopPropagation();
    togglePopover(elNcDrawer, this);
  });
  var mbSiriBtn = document.getElementById('menubar-btn-siri');
  if (mbSiriBtn) mbSiriBtn.addEventListener('click', function (e) {
    e.stopPropagation();
    togglePreviewSpotlight();
  });
  var dockLpBtn = document.getElementById('dock-icon-launchpad');
  if (dockLpBtn) dockLpBtn.addEventListener('click', function (e) {
    e.stopPropagation();
    togglePreviewLaunchpad();
  });
  var dockDlBtn = document.getElementById('dock-icon-downloads');
  if (dockDlBtn) dockDlBtn.addEventListener('click', function (e) {
    e.stopPropagation();
    togglePopover(elFanStack, null);
  });
  var ncClearBtn = document.getElementById('btn-nc-clear');
  if (ncClearBtn) ncClearBtn.addEventListener('click', function (e) {
    e.stopPropagation();
    var card = document.getElementById('preview-nc-notif');
    if (card) card.classList.add('hidden');
  });

  // Preview macOS Classic Control Center interactive bindings
  var mccFocus = document.getElementById('mcc-focus');
  if (mccFocus) mccFocus.addEventListener('click', function () { state.focusMode = !state.focusMode; syncPreviewAndControls(); pushConfig(); });
  var mccStage = document.getElementById('mcc-stage');
  if (mccStage) mccStage.addEventListener('click', function () { state.stageManager = !state.stageManager; syncPreviewAndControls(); pushConfig(); });
  var mccAir = document.getElementById('mcc-airdrop');
  if (mccAir) mccAir.addEventListener('click', function () {
    var order = ['clear', 'tinted', 'midnight'];
    applyPreset(order[(order.indexOf(state.preset) + 1) % 3]);
  });
  var mccDisp = document.getElementById('mcc-slider-disp');
  if (mccDisp) mccDisp.addEventListener('input', function (e) {
    state.displayBrightness = Number(e.target.value);
    var v = document.getElementById('mcc-disp-val'); if (v) v.textContent = e.target.value + '%';
    pushConfig();
  });
  var mccSnd = document.getElementById('mcc-slider-snd');
  if (mccSnd) mccSnd.addEventListener('input', function (e) {
    var v = document.getElementById('mcc-snd-val'); if (v) v.textContent = e.target.value + '%';
  });
  document.querySelectorAll('[data-sm-app]').forEach(function (btn) {
    btn.addEventListener('click', function () { openOrToggleAppFromDock(btn.getAttribute('data-sm-app')); });
  });

  function togglePreviewSpotlight() {
    togglePopover(elSpot, document.getElementById('menubar-btn-spotlight'));
    if (!elSpot.classList.contains('hidden')) {
      renderSpotlightGrid();
      var inp = document.getElementById('spot-input');
      if (inp) { inp.value = ''; inp.focus(); }
    }
  }
  document.getElementById('menubar-btn-spotlight').addEventListener('click', function (e) {
    e.stopPropagation();
    togglePreviewSpotlight();
  });

  document.getElementById('desktop-stage').addEventListener('click', function (e) {
    if (!e.target.closest('.tahoe-float-menu, .tahoe-wifi-popover, .tahoe-cc-floating, .macos-cc-panel, .preview-nc-drawer, .preview-launchpad, .preview-fan-stack, .tahoe-spotlight-overlay, .preview-menubar')) {
      closeAllStagePopovers();
    }
  });

  // Apple Menu actions
  document.querySelectorAll('[data-amenu]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var act = btn.getAttribute('data-amenu');
      closeAllStagePopovers();
      if (act === 'about') openOrToggleAppFromDock('glassforge');
      else if (act === 'settings') openOrToggleAppFromDock('settings');
      else if (act === 'launchpad') togglePreviewLaunchpad();
      else if (act === 'spotlight') togglePreviewSpotlight();
      else if (act === 'clear' || act === 'tinted' || act === 'midnight') applyPreset(act);
      else if (act === 'menubar-style') { state.menubarTransparent = !state.menubarTransparent; syncPreviewAndControls(); pushConfig(); }
    });
  });

  // Wi-Fi Popover toggle
  var previewWifiOn = true;
  document.getElementById('pop-wifi-switch').addEventListener('click', function () {
    previewWifiOn = !previewWifiOn;
    setSwitch('pop-wifi-switch', previewWifiOn);
    var lbl = previewWifiOn ? 'FTTH 5GHz' : 'Off';
    ['popover-label-wifi', 'cc-label-wifi'].forEach(function (id) { var e = document.getElementById(id); if (e) e.textContent = lbl; });
    var ccW = document.getElementById('cc-pill-wifi');
    if (ccW) { if (previewWifiOn) ccW.classList.add('active-tint'); else ccW.classList.remove('active-tint'); }
  });
  document.getElementById('popover-btn-settings').addEventListener('click', function () {
    closeAllStagePopovers();
    openOrToggleAppFromDock('settings');
  });

  // Modular Control Center interactive buttons inside Stage
  document.getElementById('cc-pill-wifi').addEventListener('click', function () {
    document.getElementById('pop-wifi-switch').click();
  });
  document.getElementById('cc-orb-bt').addEventListener('click', function () {
    this.classList.toggle('white-active');
  });
  document.getElementById('cc-orb-glass').addEventListener('click', function () {
    state.windows = !state.windows; syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('cc-pill-focus').addEventListener('click', function () {
    state.focusMode = !state.focusMode; syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('cc-orb-dock').addEventListener('click', function () {
    state.dock = !state.dock; syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('cc-orb-mb').addEventListener('click', function () {
    state.menubarTransparent = !state.menubarTransparent; syncPreviewAndControls(); pushConfig();
  });
  var presetOrder = ['clear', 'tinted', 'midnight'];
  document.getElementById('cc-preset-prev').addEventListener('click', function () {
    var i = (presetOrder.indexOf(state.preset) + 2) % 3;
    applyPreset(presetOrder[i]);
  });
  document.getElementById('cc-preset-next').addEventListener('click', function () {
    var i = (presetOrder.indexOf(state.preset) + 1) % 3;
    applyPreset(presetOrder[i]);
  });
  document.getElementById('cc-orb-theme').addEventListener('click', function () {
    state.themeMode = (state.themeMode === 'dark') ? 'light' : 'dark';
    syncPreviewAndControls(); pushConfig();
  });
  var styleOrder = ['default', 'dark', 'clear', 'tinted'];
  document.getElementById('cc-orb-icons').addEventListener('click', function () {
    var i = (styleOrder.indexOf(state.iconStyle) + 1) % 4;
    state.iconStyle = styleOrder[i];
    state.clearIcons = state.iconStyle === 'clear';
    syncPreviewAndControls(); pushConfig();
  });
  document.getElementById('cc-orb-spot').addEventListener('click', function () {
    togglePreviewSpotlight();
  });
  document.getElementById('cc-orb-settings').addEventListener('click', function () {
    closeAllStagePopovers(); openOrToggleAppFromDock('settings');
  });
  document.getElementById('cc-edit-controls').addEventListener('click', function () {
    closeAllStagePopovers(); window.__glassforgeNav('tray');
  });

  // Preview Spotlight Grid (`frame_02_38.2s.png`)
  var spotCatalog = {
    apps: [
      { name: 'Finder', cls: 'd-finder', sym: '📁', run: function () { openOrToggleAppFromDock('finder'); } },
      { name: 'Safari', cls: 'd-safari', sym: '🧭', run: function () { openOrToggleAppFromDock('safari'); } },
      { name: 'Terminal', cls: 'd-term', sym: '>_', run: function () { openOrToggleAppFromDock('terminal'); } },
      { name: 'Notes', cls: 'd-notes', sym: '📝', run: function () { openOrToggleAppFromDock('notes'); } },
      { name: 'Settings', cls: 'd-settings', sym: '⚙', run: function () { openOrToggleAppFromDock('settings'); } },
      { name: 'GlassForge', cls: 'd-glassforge', sym: '◈', run: function () { openOrToggleAppFromDock('glassforge'); } }
    ],
    files: [
      { name: 'Applications', cls: 'd-finder', sym: 'A', run: function () { openOrToggleAppFromDock('finder'); } },
      { name: 'Desktop', cls: 'd-safari', sym: '▢', run: function () { setPreviewMode(false); } },
      { name: 'Documents', cls: 'd-notes', sym: '▤', run: function () { openOrToggleAppFromDock('notes'); } },
      { name: 'Downloads', cls: 'd-finder', sym: '↓', run: function () { openOrToggleAppFromDock('finder'); } }
    ],
    glass: [
      { name: 'Clear Glass', cls: 'd-safari', sym: '✦', run: function () { applyPreset('clear'); } },
      { name: 'Tinted Mist', cls: 'd-finder', sym: '◐', run: function () { applyPreset('tinted'); } },
      { name: 'Midnight', cls: 'd-term', sym: '☾', run: function () { applyPreset('midnight'); } },
      { name: 'Clear Icons', cls: 'd-glassforge', sym: '◇', run: function () { state.iconStyle = 'clear'; syncPreviewAndControls(); pushConfig(); } }
    ],
    system: [
      { name: 'Appearance', cls: 'd-settings', sym: '◑', run: function () { openOrToggleAppFromDock('settings'); } },
      { name: 'Menu Bar', cls: 'd-finder', sym: '▔', run: function () { state.menubarTransparent = !state.menubarTransparent; syncPreviewAndControls(); pushConfig(); } },
      { name: 'Tray Bridge', cls: 'd-glassforge', sym: '⊞', run: function () { window.__glassforgeNav('tray'); } },
      { name: 'Toggle Dark', cls: 'd-term', sym: '☀', run: function () { state.themeMode = state.themeMode === 'dark' ? 'light' : 'dark'; syncPreviewAndControls(); pushConfig(); } }
    ]
  };

  function evalPreviewSpotlightMath(raw) {
    var s = raw.trim();
    if (!s) return null;
    var low = s.toLowerCase();
    // Unit & currency conversions (matching native Spotlight)
    var mConv = low.match(/^(-?\d+(?:\.\d+)?)\s*([a-z°]+)\s+(?:to|in)\s+([a-z°]+)$/);
    if (mConv) {
      var val = parseFloat(mConv[1]);
      var from = mConv[2], to = mConv[3];
      var out = null, unitOut = to;
      if ((from === 'kg' || from === 'kilograms') && (to === 'lb' || to === 'lbs' || to === 'pounds')) { out = val * 2.20462262; unitOut = 'pounds'; }
      else if ((from === 'lb' || from === 'lbs' || from === 'pounds') && (to === 'kg' || to === 'kilograms')) { out = val / 2.20462262; unitOut = 'kg'; }
      else if ((from === 'f' || from === '°f' || from === 'fahrenheit') && (to === 'c' || to === '°c' || to === 'celsius')) { out = (val - 32) * 5 / 9; unitOut = '°C'; }
      else if ((from === 'c' || from === '°c' || from === 'celsius') && (to === 'f' || to === '°f' || to === 'fahrenheit')) { out = val * 9 / 5 + 32; unitOut = '°F'; }
      else if ((from === 'mi' || from === 'miles') && (to === 'km' || to === 'kilometers')) { out = val * 1.609344; unitOut = 'km'; }
      else if ((from === 'km' || from === 'kilometers') && (to === 'mi' || to === 'miles')) { out = val / 1.609344; unitOut = 'miles'; }
      else if ((from === 'cm') && (to === 'in' || to === 'inches')) { out = val / 2.54; unitOut = 'inches'; }
      else if ((from === 'in' || from === 'inches') && (to === 'cm')) { out = val * 2.54; unitOut = 'cm'; }
      else if (from === 'usd' && to === 'eur') { out = val * 0.92; unitOut = 'EUR'; }
      else if (from === 'eur' && to === 'usd') { out = val / 0.92; unitOut = 'USD'; }
      if (out !== null && isFinite(out)) {
        return { title: (Math.round(out * 100) / 100) + ' ' + unitOut, sub: s + ' · Unit Conversion' };
      }
    }
    var mPct = low.match(/^(-?\d+(?:\.\d+)?)%\s+of\s+(-?\d+(?:\.\d+)?)$/);
    if (mPct) {
      var resPct = (parseFloat(mPct[1]) / 100) * parseFloat(mPct[2]);
      return { title: String(Math.round(resPct * 10000) / 10000), sub: s + ' · Percentage' };
    }
    if (/^[0-9+\-*/().\s]+$/.test(s) && /[+\-*/]/.test(s)) {
      try {
        var r = Function('"use strict";return (' + s + ')')();
        if (typeof r === 'number' && isFinite(r)) {
          return { title: String(Math.round(r * 100000) / 100000), sub: s + ' = ' + r + ' · Calculator' };
        }
      } catch (_) {}
    }
    return null;
  }

  function renderSpotlightGrid() {
    var grid = document.getElementById('spot-apps-grid');
    var titleEl = document.getElementById('spot-panel-title');
    var inp = document.getElementById('spot-input');
    if (!grid) return;
    var raw = (inp ? inp.value : '').trim();
    var q = raw.toLowerCase();
    var calc = evalPreviewSpotlightMath(raw);
    var list = spotCatalog[state.spotTab] || spotCatalog.apps;
    if (q) {
      list = [].concat(spotCatalog.apps, spotCatalog.files, spotCatalog.glass, spotCatalog.system).filter(function (x) {
        return x.name.toLowerCase().indexOf(q) !== -1;
      }).slice(0, 8);
    }
    var titles = { apps: 'Applications', files: 'Quick Folders', glass: 'macOS Liquid Glass', system: 'System Settings' };
    if (titleEl) titleEl.textContent = calc ? 'Calculator & Conversion' : (q ? 'Top Hits' : (titles[state.spotTab] || 'Applications'));
    grid.innerHTML = '';
    if (calc) {
      var hero = document.createElement('div');
      hero.style.cssText = 'grid-column:1/-1;display:flex;align-items:center;justify-content:space-between;padding:8px 12px;border-radius:10px;background:rgba(0,122,255,0.14);border:1px solid rgba(0,122,255,0.28);margin-bottom:4px;';
      hero.innerHTML = '<div><div style="font-size:18px;font-weight:700;color:#111;">' + calc.title + '</div><div style="font-size:10.5px;color:rgba(18,22,28,0.68);">' + calc.sub + '</div></div><span style="font-size:18px;">=</span>';
      grid.appendChild(hero);
    }
    list.forEach(function (item) {
      var btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'spot-app-tile';
      btn.innerHTML = '<span class="classic-dock-icon ' + item.cls + ' style-' + state.iconStyle + '" style="width:36px;height:36px;font-size:14px;">' + item.sym + '</span><span class="truncate" style="max-width:90px;">' + item.name + '</span>';
      btn.addEventListener('click', function () {
        closeAllStagePopovers();
        item.run();
      });
      grid.appendChild(btn);
    });
  }

  document.querySelectorAll('[data-spot-tab]').forEach(function (btn) {
    btn.addEventListener('click', function () {
      state.spotTab = btn.getAttribute('data-spot-tab');
      setActiveByAttr('[data-spot-tab]', 'data-spot-tab', state.spotTab);
      renderSpotlightGrid();
    });
  });
  var spotInp = document.getElementById('spot-input');
  if (spotInp) spotInp.addEventListener('input', renderSpotlightGrid);

  // Settings window tabs inside preview
  document.querySelectorAll('.settings-tab-btn').forEach(function (btn) {
    btn.addEventListener('click', function () {
      var tab = btn.getAttribute('data-settings-tab');
      setActiveByAttr('.settings-tab-btn', 'data-settings-tab', tab);
      ['appearance', 'menubar', 'dock', 'sound'].forEach(function (p) {
        var pan = document.getElementById('settings-panel-' + p);
        if (pan) { if (p === tab) pan.classList.remove('hidden'); else pan.classList.add('hidden'); }
      });
    });
  });
  var stVol = document.getElementById('settings-slider-volume');
  if (stVol) stVol.addEventListener('input', function (e) {
    var v = document.getElementById('settings-sound-val');
    if (v) v.textContent = e.target.value + ' %';
  });

  syncPreviewAndControls();
  postIpc({ cmd: 'init' });
})();
"##;
