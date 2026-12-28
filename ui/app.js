(() => {
  const pendingCalls = new Map();
  let callSeq = 1;

  function invoke(action, payload = {}) {
    return new Promise((resolve, reject) => {
      const id = String(callSeq++);
      pendingCalls.set(id, { resolve, reject });
      if (window.ipc && typeof window.ipc.postMessage === 'function') {
        window.ipc.postMessage(JSON.stringify({ id, action, payload }));
      } else {
        reject(new Error('IPC unavailable'));
      }
    });
  }

  window.__aetherOnResponse = (msg) => {
    const entry = pendingCalls.get(msg.id);
    if (!entry) return;
    pendingCalls.delete(msg.id);
    if (msg.ok) entry.resolve(msg.data);
    else entry.reject(new Error(msg.error || 'Engine error'));
  };

  window.__aetherOnEvent = (packet) => {
    if (!packet) return;
    if (packet.event === 'telemetry' && packet.data) {
      state.telemetry = packet.data.telemetry;
      state.playback = packet.data.playback;
      renderStatusBar();
      syncInspectorControls();
    }
  };

  // Antigravity-style Themes & Fonts
  const THEMES = [
    { id: 'default-dark', name: 'Default Dark', swatch: '#FAFAFA' },
    { id: 'legacy-dark', name: 'Legacy Dark', swatch: '#9CA3AF' },
    { id: 'catppuccin', name: 'Catppuccin', swatch: '#CBA6F7' },
    { id: 'dracula', name: 'Dracula', swatch: '#BD93F9' },
    { id: 'everforest', name: 'Everforest', swatch: '#A7C080' },
    { id: 'gruvbox', name: 'Gruvbox Material', swatch: '#E78A4E' },
    { id: 'monokai', name: 'Monokai', swatch: '#A6E22E' },
    { id: 'nord', name: 'Nord', swatch: '#88C0D0' },
    { id: 'one-dark-pro', name: 'One Dark Pro', swatch: '#61AFEF' },
    { id: 'tokyo-night', name: 'Tokyo Night', swatch: '#7AA2F7' },
    { id: 'solarized-dark', name: 'Solarized Dark', swatch: '#2AA198' },
    { id: 'vesper', name: 'Vesper', swatch: '#FFC799' },
  ];

  const FONTS = [
    { id: 'system', name: 'System UI' },
    { id: 'inter', name: 'Inter' },
    { id: 'segoe', name: 'Segoe UI Variable' },
    { id: 'mono', name: 'JetBrains Mono' },
  ];

  const ICON_CHECK = `<svg class="ag-item-check" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>`;
  const ICON_PAUSE = `<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16" rx="1.2"/><rect x="14" y="4" width="4" height="16" rx="1.2"/></svg>`;
  const ICON_PLAY = `<svg width="13" height="13" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>`;
  const ICON_MUTED = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/></svg>`;
  const ICON_VOLUME = `<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M11 5L6 9H2v6h4l5 4V5z"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>`;

  const I18N = {
    ru: {
      nav_library: 'Мои обои',
      nav_workshop: 'Мастерская',
      nav_create: 'Создать и залить',
      nav_displays: 'Мониторы',
      nav_settings: 'Настройки',
      lbl_theme: 'Тема оформления',
      lbl_theme_desc: '12 цветовых палитр с мгновенным переключением',
      lbl_font: 'Шрифт интерфейса',
      lbl_font_desc: 'Гарнитура текста во всём приложении',
      set_appear_title: 'Внешний вид',
      filter_all: 'Все',
      filter_video: 'Видео',
      filter_shader: 'Шейдеры',
      tag_interactive: 'Интерактив',
      tag_minimal: 'Минимализм',
      btn_import: 'Импорт',
      btn_apply: 'Применить',
      btn_applied: 'Активно',
      lbl_monitor: 'Монитор',
      lbl_speed: 'Скорость',
      lbl_volume: 'Громкость',
      lbl_fit: 'Масштаб',
      fit_cover: 'Заполнить',
      fit_contain: 'Вписать',
      fit_stretch: 'Растянуть',
      btn_export_pkg: '.aether',
      btn_share_ws: 'Залить',
      btn_install_url: 'По ссылке',
      btn_upload_yours: 'Залить обои',
      create_title: 'Создать и залить',
      ctype_video: 'Видео / GIF',
      ctype_shader: 'GLSL Шейдер',
      lbl_source_file: 'Файл',
      dropzone_empty: 'Файл не выбран (.mp4, .webm, .gif)',
      dropzone_hint: '4K 60 FPS аппаратное воспроизведение',
      btn_choose_file: 'Выбрать',
      lbl_code: 'Код',
      lbl_name: 'Название',
      lbl_author: 'Автор',
      lbl_desc: 'Описание',
      lbl_tags: 'Теги',
      lbl_resolution: 'Разрешение',
      chk_export_pkg: 'Собрать портативный пакет .aether для отправки друзьям',
      btn_build_save: 'Сохранить в библиотеку',
      btn_build_upload: 'Собрать и залить в Мастерскую',
      btn_open_exports: 'Папка экспортов',
      lbl_live_preview: 'Предпросмотр',
      btn_capture_thumb: 'Снять кадр',
      stage_placeholder: 'Выберите файл или напишите шейдер',
      thumb_auto: 'Обложка: авто',
      thumb_captured: 'Обложка: кадр снят',
      btn_span_all: 'На все мониторы',
      set_perf_title: 'Производительность',
      set_fs_title: 'Автопауза в играх и полноэкранном режиме',
      set_fs_desc: 'Останавливает рендер при запуске игр и полноэкранного видео',
      set_bat_title: 'Пауза при работе от батареи',
      set_bat_desc: 'Экономит заряд ноутбука без подключения к сети',
      set_mute_title: 'Глушить звук обоев в играх',
      set_mute_desc: 'Отключает аудио видеообоев в полноэкранных приложениях',
      set_mouse_title: 'Реакция на курсор рабочего стола',
      set_mouse_desc: 'Передаёт координаты мыши в интерактивные шейдеры и HTML-сцены',
      set_sys_title: 'Система',
      set_autostart_title: 'Запускать вместе с Windows',
      set_autostart_desc: 'Тихий запуск в системный трей при старте',
      set_tray_title: 'Сворачивать в трей при закрытии',
      set_tray_desc: 'Обои остаются активными после закрытия окна',
      set_lang_title: 'Язык / Language',
      set_ws_title: 'Мастерская и публикация (GitHub)',
      set_gh_repo: 'Репозиторий Мастерской (owner/repo)',
      set_gh_token: 'GitHub Token (опционально — для прямой заливки без браузера)',
      set_reg_url: 'URL реестра catalog.json',
      btn_save: 'Сохранить',
      set_folder_title: 'Папка с обоями',
      btn_open_folder: 'Открыть',
      modal_url_title: 'Установить по ссылке',
      modal_url_desc: 'Прямая ссылка на .aether, .mp4, .webm или .glsl (например, GitHub Releases).',
      btn_cancel: 'Отмена',
      btn_download_install: 'Установить',
      status_live: 'Активно',
      status_paused_fs: 'Пауза · Игра',
      status_paused_bat: 'Пауза · Батарея',
      status_paused_manual: 'Пауза',
      status_idle: 'Остановлено',
      ws_install: 'Установить',
      ws_installing: 'Загрузка...',
      ws_installed: 'Применить',
      search_lib_ph: 'Поиск... (Ctrl+K)',
      search_ws_ph: 'Поиск в мастерской...',
      empty_title: 'Ничего не найдено',
      empty_desc: 'Измените фильтр или импортируйте свои обои.',
      all_monitors: 'Все мониторы',
      primary_monitor: 'Основной монитор',
      mon_active: 'Активен',
      mon_use: 'Выбрать',
      live_badge: 'Активно',
      uploaded_ok: 'Опубликовано в GitHub Workshop!',
      upload_browser: 'Пакет .aether готов — открыл форму публикации на GitHub',
      ws_desc_map: {
        'ws-neon-horizon': 'Перспективная ретро-сетка и солнечный диск с реакцией на курсор в 60 FPS.',
        'ws-black-hole': 'Релятивистская чёрная дыра со светящимся аккреционным диском и гравитационным искажением.',
        'ws-liquid-mercury': 'Шёлковый монохромный жидкий хром, плавно изгибающийся вокруг курсора.',
        'ws-arctic-waves': 'Шесть плавных атмосферных волн на тёмном фоне с минимальной нагрузкой на GPU.',
        'ws-matrix-pulse': 'Чистый моноширинный поток кода в тёмной палитре GitHub.',
        'ws-mono-topo': 'Медленно перетекающие топографические линии в спокойном минимализме.',
        'ws-constellation': 'Интерактивная монохромная сеть частиц, притягивающаяся к курсору мыши.',
        'ws-minimal-analog': 'Минималистичные швейцарские аналоговые часы с плавной секундной стрелкой.',
        'ws-tunnel-warp': 'Бесконечный геометрический монохромный тоннель с наклоном за курсором.',
        'ws-sakura-night': 'Спокойный ночной дрейф светящихся лепестков сакуры на тёмном небе.',
        'ws-velvet-smoke': 'Мягкий объёмный обсидиановый дым для чистого и спокойного рабочего стола.',
        'ws-pulse-spectrum': 'Минималистичный монохромный спектр волн с реакцией на движение мыши.',
      },
    },
    en: {
      nav_library: 'Library',
      nav_workshop: 'Workshop',
      nav_create: 'Create & Upload',
      nav_displays: 'Displays',
      nav_settings: 'Settings',
      lbl_theme: 'Theme',
      lbl_theme_desc: '12 curated themes with instant switching',
      lbl_font: 'Interface Font',
      lbl_font_desc: 'Typeface used across the application',
      set_appear_title: 'Appearance',
      filter_all: 'All',
      filter_video: 'Video',
      filter_shader: 'Shaders',
      tag_interactive: 'Interactive',
      tag_minimal: 'Minimal',
      btn_import: 'Import',
      btn_apply: 'Apply',
      btn_applied: 'Active',
      lbl_monitor: 'Display',
      lbl_speed: 'Speed',
      lbl_volume: 'Volume',
      lbl_fit: 'Fit',
      fit_cover: 'Cover',
      fit_contain: 'Contain',
      fit_stretch: 'Stretch',
      btn_export_pkg: '.aether',
      btn_share_ws: 'Upload',
      btn_install_url: 'From URL',
      btn_upload_yours: 'Upload',
      create_title: 'Create & Upload',
      ctype_video: 'Video / GIF',
      ctype_shader: 'GLSL Shader',
      lbl_source_file: 'File',
      dropzone_empty: 'No file selected (.mp4, .webm, .gif)',
      dropzone_hint: 'Hardware-accelerated 4K 60 FPS playback',
      btn_choose_file: 'Browse',
      lbl_code: 'Code',
      lbl_name: 'Title',
      lbl_author: 'Author',
      lbl_desc: 'Description',
      lbl_tags: 'Tags',
      lbl_resolution: 'Resolution',
      chk_export_pkg: 'Also build a portable .aether package to share with friends',
      btn_build_save: 'Save to Library',
      btn_build_upload: 'Build & Upload to Workshop',
      btn_open_exports: 'Exports Folder',
      lbl_live_preview: 'Preview',
      btn_capture_thumb: 'Capture Frame',
      stage_placeholder: 'Choose a file or write a shader',
      thumb_auto: 'Thumbnail: auto',
      thumb_captured: 'Thumbnail: captured',
      btn_span_all: 'Span All Displays',
      set_perf_title: 'Performance',
      set_fs_title: 'Auto-pause on fullscreen games',
      set_fs_desc: 'Freezes wallpaper rendering during fullscreen games and video',
      set_bat_title: 'Pause on battery power',
      set_bat_desc: 'Saves laptop battery while unplugged',
      set_mute_title: 'Mute wallpaper audio in fullscreen',
      set_mute_desc: 'Silences video wallpapers while gaming',
      set_mouse_title: 'Interactive desktop cursor',
      set_mouse_desc: 'Forwards smooth cursor movement to shaders and HTML scenes',
      set_sys_title: 'System',
      set_autostart_title: 'Start with Windows',
      set_autostart_desc: 'Launch silently into the tray at login',
      set_tray_title: 'Minimize to tray on close',
      set_tray_desc: 'Keep live wallpapers active after closing the window',
      set_lang_title: 'Language / Язык',
      set_ws_title: 'Workshop & Publishing (GitHub)',
      set_gh_repo: 'Workshop Repository (owner/repo)',
      set_gh_token: 'GitHub Token (optional — for direct 1-click upload without browser)',
      set_reg_url: 'Registry catalog.json URL',
      btn_save: 'Save',
      set_folder_title: 'Wallpapers folder',
      btn_open_folder: 'Open',
      modal_url_title: 'Install from URL',
      modal_url_desc: 'Direct link to .aether, .mp4, .webm, or .glsl (e.g. GitHub Releases).',
      btn_cancel: 'Cancel',
      btn_download_install: 'Install',
      status_live: 'Active',
      status_paused_fs: 'Paused · Game',
      status_paused_bat: 'Paused · Battery',
      status_paused_manual: 'Paused',
      status_idle: 'Idle',
      ws_install: 'Install',
      ws_installing: 'Installing...',
      ws_installed: 'Apply',
      search_lib_ph: 'Search... (Ctrl+K)',
      search_ws_ph: 'Search workshop...',
      empty_title: 'Nothing found',
      empty_desc: 'Adjust your filter or import a wallpaper.',
      all_monitors: 'All Displays',
      primary_monitor: 'Primary Display',
      mon_active: 'Active',
      mon_use: 'Select',
      live_badge: 'Active',
      uploaded_ok: 'Published to GitHub Workshop!',
      upload_browser: 'Exported .aether — opened GitHub submission page',
      ws_desc_map: {},
    },
  };

  function lang() {
    return state.settings?.language === 'en' ? 'en' : 'ru';
  }
  function t(key) {
    const l = lang();
    return (I18N[l] && I18N[l][key]) || I18N.en[key] || key;
  }

  const state = {
    view: 'library',
    wallpapers: [],
    monitors: [],
    playback: null,
    settings: null,
    telemetry: null,
    selectedId: null,
    libraryFilter: 'all',
    libraryQuery: '',
    workshopCatalog: null,
    workshopTag: 'all',
    workshopQuery: '',
    installingWsIds: new Set(),
    creator: { type: 'video', filePath: null, fileName: null, previewUrl: null, thumbnailDataUrl: null },
  };

  const DEFAULT_SHADER = `void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    vec2 m = (iMouse.xy - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime * 0.5;
    float d = length(uv - m * 0.35);
    float w = sin(d * 18.0 - t * 2.8) * 0.5 + 0.5;
    vec3 col = vec3(0.035) + vec3(0.88) * (w * exp(-d * 2.2) * 0.42);
    fragColor = vec4(col, 1.0);
}`;

  const DEFAULT_HTML = `<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{margin:0;width:100vw;height:100vh;overflow:hidden;background:#09090B;display:block}
</style></head><body>
<canvas id="c"></canvas>
<script>
const c=document.getElementById('c'),x=c.getContext('2d');
let t=0; function r(){c.width=innerWidth;c.height=innerHeight;} onresize=r; r();
(function f(){ requestAnimationFrame(f); if(window.__aetherPaused)return; t+=0.015*(window.__aetherSpeed||1);
x.fillStyle='#09090B'; x.fillRect(0,0,c.width,c.height);
const g=x.createRadialGradient(c.width/2+Math.sin(t)*120,c.height/2,20,c.width/2,c.height/2,440);
g.addColorStop(0,'rgba(255,255,255,0.16)'); g.addColorStop(1,'rgba(9,9,11,0)');
x.fillStyle=g; x.fillRect(0,0,c.width,c.height); })();
</script></body></html>`;

  async function init() {
    bindEvents();
    document.getElementById('creator-code').value = DEFAULT_SHADER;

    try {
      const snap = await invoke('get_snapshot');
      applySnapshot(snap);
      applyThemeAndFont();
      applyTranslations();
      renderAll();
    } catch (e) {
      showToast(e.message, 'error');
    }

    loadWorkshop();
  }

  function applySnapshot(snap) {
    state.wallpapers = snap.wallpapers || [];
    state.monitors = snap.monitors || [];
    state.playback = snap.playback;
    state.settings = snap.settings;
    state.telemetry = snap.telemetry;
    if (!state.selectedId || !state.wallpapers.some((w) => w.id === state.selectedId)) {
      state.selectedId =
        state.playback?.wallpaper_id || (state.wallpapers[0] ? state.wallpapers[0].id : null);
    }
  }

  function applyThemeAndFont() {
    const themeId = state.settings?.theme || 'default-dark';
    const fontId = state.settings?.font_family || 'system';
    document.documentElement.setAttribute('data-theme', themeId);
    document.documentElement.setAttribute('data-font', fontId);
    renderThemeMenus();
    renderFontMenu();
  }

  function renderThemeMenus() {
    const activeId = state.settings?.theme || 'default-dark';
    const activeTheme = THEMES.find((x) => x.id === activeId) || THEMES[0];

    document.getElementById('dd-theme-label').textContent = activeTheme.name;
    document.getElementById('dd-theme-swatch').style.background = activeTheme.swatch;

    const markup = THEMES.map(
      (th) => `
        <button class="ag-item ${th.id === activeId ? 'selected' : ''}" role="option" data-theme-pick="${th.id}">
          <span class="ag-swatch" style="background:${th.swatch}"></span>
          <span>${esc(th.name)}</span>
          ${ICON_CHECK}
        </button>
      `
    ).join('');

    ['dd-theme-menu', 'rail-theme-menu'].forEach((menuId) => {
      const menu = document.getElementById(menuId);
      menu.innerHTML = markup;
      menu.querySelectorAll('[data-theme-pick]').forEach((btn) => {
        btn.addEventListener('click', async (e) => {
          e.stopPropagation();
          const chosen = btn.getAttribute('data-theme-pick');
          closeAllMenus();
          if (!state.settings) return;
          state.settings.theme = chosen;
          applyThemeAndFont();
          await persistSettings(state.settings);
        });
      });
    });
  }

  function renderFontMenu() {
    const activeId = state.settings?.font_family || 'system';
    const activeFont = FONTS.find((x) => x.id === activeId) || FONTS[0];
    document.getElementById('dd-font-label').textContent = activeFont.name;

    const menu = document.getElementById('dd-font-menu');
    menu.innerHTML = FONTS.map(
      (f) => `
        <button class="ag-item ${f.id === activeId ? 'selected' : ''}" role="option" data-font-pick="${f.id}">
          <span>${esc(f.name)}</span>
          ${ICON_CHECK}
        </button>
      `
    ).join('');

    menu.querySelectorAll('[data-font-pick]').forEach((btn) => {
      btn.addEventListener('click', async (e) => {
        e.stopPropagation();
        const chosen = btn.getAttribute('data-font-pick');
        closeAllMenus();
        if (!state.settings) return;
        state.settings.font_family = chosen;
        applyThemeAndFont();
        await persistSettings(state.settings);
      });
    });
  }

  function closeAllMenus() {
    ['dd-theme-menu', 'dd-font-menu', 'rail-theme-menu'].forEach((id) => {
      const el = document.getElementById(id);
      if (el) el.classList.add('hidden');
    });
  }

  function applyTranslations() {
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      el.textContent = t(el.getAttribute('data-i18n'));
    });
    document.querySelectorAll('[data-tooltip-i18n]').forEach((el) => {
      el.title = t(el.getAttribute('data-tooltip-i18n'));
    });
    document.getElementById('library-search').placeholder = t('search_lib_ph');
    document.getElementById('workshop-search').placeholder = t('search_ws_ph');
    document.getElementById('btn-quick-lang').textContent = lang().toUpperCase();
  }

  function renderAll() {
    renderStatusBar();
    renderLibraryGrid();
    renderInspector();
    renderDisplays();
    renderSettings();
    if (state.workshopCatalog) renderWorkshopGrid();
  }

  function renderStatusBar() {
    const dot = document.getElementById('engine-status-dot');
    const lbl = document.getElementById('engine-status-text');
    const ram = document.getElementById('engine-ram-metric');
    const nameEl = document.getElementById('dock-active-name');
    const subEl = document.getElementById('dock-active-sub');
    const thumbEl = document.getElementById('dock-thumb');
    const pauseBtn = document.getElementById('dock-btn-pause');
    const muteBtn = document.getElementById('dock-btn-mute');

    const pb = state.playback;
    const tel = state.telemetry;
    if (tel) ram.textContent = `${tel.memory_mb.toFixed(0)} MB`;

    const activeWp = state.wallpapers.find((w) => w.id === pb?.wallpaper_id);
    if (activeWp) {
      nameEl.textContent = activeWp.name;
      subEl.textContent = `${activeWp.author} · ${activeWp.resolution}`;
      thumbEl.src = activeWp.thumbnail_url;
      thumbEl.style.opacity = '1';
    } else {
      nameEl.textContent = '—';
      subEl.textContent = t('status_idle');
      thumbEl.removeAttribute('src');
      thumbEl.style.opacity = '0.25';
    }

    dot.classList.remove('paused', 'idle');
    if (!pb?.wallpaper_id) {
      dot.classList.add('idle');
      lbl.textContent = t('status_idle');
    } else if (pb.paused_manual) {
      dot.classList.add('paused');
      lbl.textContent = t('status_paused_manual');
    } else if (pb.paused_auto) {
      dot.classList.add('paused');
      lbl.textContent = pb.pause_reason === 'battery' ? t('status_paused_bat') : t('status_paused_fs');
    } else {
      lbl.textContent = t('status_live');
    }

    const isPaused = Boolean(pb?.paused_manual || pb?.paused_auto);
    pauseBtn.innerHTML = isPaused ? ICON_PLAY : ICON_PAUSE;
    pauseBtn.classList.toggle('active', Boolean(pb?.paused_manual));

    const isMuted = !pb || pb.muted;
    muteBtn.innerHTML = isMuted ? ICON_MUTED : ICON_VOLUME;
    muteBtn.classList.toggle('active', !isMuted);
  }

  function renderLibraryGrid() {
    const grid = document.getElementById('library-grid');
    const q = state.libraryQuery.trim().toLowerCase();
    const list = state.wallpapers.filter((w) => {
      if (state.libraryFilter !== 'all' && w.type !== state.libraryFilter) return false;
      if (!q) return true;
      return (
        w.name.toLowerCase().includes(q) ||
        w.author.toLowerCase().includes(q) ||
        (w.tags || []).some((tg) => tg.toLowerCase().includes(q))
      );
    });

    if (list.length === 0) {
      grid.innerHTML = `<div class="empty-state"><h3>${esc(t('empty_title'))}</h3><p>${esc(t('empty_desc'))}</p></div>`;
      return;
    }

    grid.innerHTML = list
      .map((w) => {
        const selected = w.id === state.selectedId;
        const active = state.playback?.wallpaper_id === w.id;
        return `
          <article class="media-tile ${selected ? 'selected' : ''}" role="listitem" tabindex="0" data-id="${esc(w.id)}">
            <div class="tile-art">
              <img src="${esc(w.thumbnail_url)}" alt="${esc(w.name)}" loading="lazy" />
              ${active ? `<span class="tile-live-dot">${esc(t('live_badge'))}</span>` : ''}
            </div>
            <div class="tile-meta">
              <div class="tile-title">${esc(w.name)}</div>
              <div class="tile-sub">${esc(w.type.toUpperCase())}</div>
            </div>
          </article>
        `;
      })
      .join('');

    grid.querySelectorAll('.media-tile').forEach((tile) => {
      const id = tile.getAttribute('data-id');
      tile.addEventListener('click', () => {
        state.selectedId = id;
        renderLibraryGrid();
        renderInspector();
      });
      tile.addEventListener('dblclick', () => applyWallpaperById(id));
      tile.addEventListener('keydown', (e) => {
        if (e.key === 'Enter') {
          state.selectedId = id;
          applyWallpaperById(id);
        }
      });
    });
  }

  let lastPreviewId = null;

  function renderInspector() {
    const panel = document.getElementById('inspector-panel');
    const wp = state.wallpapers.find((w) => w.id === state.selectedId);
    if (!wp) {
      panel.classList.add('hidden');
      return;
    }
    panel.classList.remove('hidden');

    document.getElementById('insp-title').textContent = wp.name;
    document.getElementById('insp-author').textContent = wp.author;
    document.getElementById('insp-res').textContent = wp.resolution;
    document.getElementById('insp-size').textContent = formatBytes(wp.file_size_bytes || 0);
    document.getElementById('insp-desc').textContent = wp.description || '';

    const active = state.playback?.wallpaper_id === wp.id;
    document.getElementById('insp-btn-apply').textContent = active ? t('btn_applied') : t('btn_apply');

    if (lastPreviewId !== wp.id) {
      lastPreviewId = wp.id;
      const box = document.getElementById('inspector-preview');
      if (wp.type === 'video' && !wp.entry.toLowerCase().endsWith('.gif')) {
        box.innerHTML = `<video src="${esc(wp.entry_url)}" autoplay loop muted playsinline></video>`;
      } else {
        box.innerHTML = `<iframe src="http://aether.localhost/player?id=${encodeURIComponent(wp.id)}&muted=true&speed=1" sandbox="allow-scripts allow-same-origin"></iframe>`;
      }
    }

    const monSelect = document.getElementById('insp-monitor-select');
    const target = state.playback?.monitor_target || 'primary';
    monSelect.innerHTML = [
      `<option value="primary" ${target === 'primary' ? 'selected' : ''}>${esc(t('primary_monitor'))}</option>`,
      ...state.monitors.map(
        (m) =>
          `<option value="${m.id}" ${target === String(m.id) ? 'selected' : ''}>${esc(m.name)} (${m.width}×${m.height})</option>`
      ),
      `<option value="all" ${target === 'all' ? 'selected' : ''}>${esc(t('all_monitors'))}</option>`,
    ].join('');

    syncInspectorControls();
  }

  function syncInspectorControls() {
    const pb = state.playback;
    if (!pb) return;
    document.getElementById('insp-speed').value = String(pb.speed);
    document.getElementById('insp-speed-val').textContent = `${Number(pb.speed).toFixed(2)}×`;
    const volPct = Math.round((pb.muted ? 0 : pb.volume) * 100);
    document.getElementById('insp-volume').value = String(volPct);
    document.getElementById('insp-vol-val').textContent = `${volPct}%`;
    document.querySelectorAll('#insp-fit-group .tab-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.getAttribute('data-fit') === pb.fit_mode);
    });
  }

  async function applyWallpaperById(wpId) {
    try {
      const monitorTarget = document.getElementById('insp-monitor-select')?.value || 'primary';
      state.playback = await invoke('apply_wallpaper', {
        wallpaper_id: wpId,
        monitor_target: monitorTarget,
      });
      renderStatusBar();
      renderLibraryGrid();
      renderInspector();
      const wp = state.wallpapers.find((w) => w.id === wpId);
      showToast(wp ? wp.name : 'Applied');
    } catch (e) {
      showToast(e.message, 'error');
    }
  }

  async function loadWorkshop() {
    const grid = document.getElementById('workshop-grid');
    grid.innerHTML = `<div class="empty-state"><h3>...</h3></div>`;
    try {
      const res = await invoke('fetch_workshop');
      state.workshopCatalog = res.catalog;
      renderWorkshopGrid();
    } catch (e) {
      grid.innerHTML = `<div class="empty-state"><h3>${esc(e.message)}</h3></div>`;
    }
  }

  function renderWorkshopGrid() {
    const grid = document.getElementById('workshop-grid');
    const items = state.workshopCatalog?.items || [];
    const q = state.workshopQuery.trim().toLowerCase();

    const filtered = items.filter((item) => {
      if (state.workshopTag !== 'all') {
        const hit =
          (item.tags || []).some((tg) => tg.toLowerCase() === state.workshopTag.toLowerCase()) ||
          item.type.toLowerCase() === state.workshopTag.toLowerCase();
        if (!hit) return false;
      }
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.author.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q)
      );
    });

    if (filtered.length === 0) {
      grid.innerHTML = `<div class="empty-state"><h3>${esc(t('empty_title'))}</h3><p>${esc(t('empty_desc'))}</p></div>`;
      return;
    }

    const descOverrides = I18N[lang()].ws_desc_map || {};

    grid.innerHTML = filtered
      .map((item) => {
        const installed = state.wallpapers.some((w) => w.id === item.id);
        const busy = state.installingWsIds.has(item.id);
        const thumbUrl =
          item.thumbnail_url ||
          (item.builtin_ref ? `http://aether.localhost/ws-thumb/${encodeURIComponent(item.builtin_ref)}` : '');
        const sizeStr = `${Number(item.size_mb || 0.1).toFixed(1)} MB`;
        const desc = descOverrides[item.id] || item.description;

        return `
          <article class="ws-tile" role="listitem">
            <div class="ws-art">
              <img src="${esc(thumbUrl)}" alt="${esc(item.name)}" loading="lazy" />
              <span class="ws-art-tag">${esc(item.type)}</span>
            </div>
            <div class="ws-row-top">
              <div class="ws-info">
                <div class="ws-name">${esc(item.name)}</div>
                <div class="ws-meta">
                  <span>${esc(item.author)}</span>
                  <span>·</span>
                  <span class="mono-num">↓ ${formatCount(item.downloads)}</span>
                  <span>·</span>
                  <span class="mono-num">${sizeStr}</span>
                </div>
              </div>
              <button class="btn ${installed ? 'btn-subtle' : 'btn-white'} btn-sm ws-install-btn" data-ws-id="${esc(item.id)}" ${busy ? 'disabled' : ''}>
                ${busy ? esc(t('ws_installing')) : installed ? esc(t('ws_installed')) : esc(t('ws_install'))}
              </button>
            </div>
            <p class="ws-desc">${esc(desc)}</p>
          </article>
        `;
      })
      .join('');

    grid.querySelectorAll('.ws-install-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const wsId = btn.getAttribute('data-ws-id');
        const entry = (state.workshopCatalog?.items || []).find((i) => i.id === wsId);
        if (!entry) return;
        if (state.wallpapers.some((w) => w.id === entry.id)) {
          await applyWallpaperById(entry.id);
          return;
        }
        state.installingWsIds.add(wsId);
        renderWorkshopGrid();
        try {
          const item = await invoke('install_workshop_item', entry);
          const snap = await invoke('get_snapshot');
          applySnapshot(snap);
          state.selectedId = item.id;
          renderAll();
          showToast(item.name);
        } catch (err) {
          showToast(err.message, 'error');
        } finally {
          state.installingWsIds.delete(wsId);
          renderWorkshopGrid();
        }
      });
    });
  }

  let shaderAnimId = null;

  function switchCreatorType(type) {
    state.creator.type = type;
    state.creator.thumbnailDataUrl = null;
    document.getElementById('creator-thumb-status').textContent = t('thumb_auto');
    document.querySelectorAll('#creator-type-tabs .tab-btn').forEach((b) => {
      b.classList.toggle('active', b.getAttribute('data-ctype') === type);
    });
    const fileSec = document.getElementById('creator-file-section');
    const codeSec = document.getElementById('creator-code-section');
    const codeEl = document.getElementById('creator-code');

    if (type === 'video') {
      fileSec.classList.remove('hidden');
      codeSec.classList.add('hidden');
      renderCreatorVideoPreview();
    } else if (type === 'shader') {
      fileSec.classList.add('hidden');
      codeSec.classList.remove('hidden');
      if (!codeEl.value.includes('mainImage')) codeEl.value = DEFAULT_SHADER;
      renderCreatorShaderPreview();
    } else {
      fileSec.classList.remove('hidden');
      codeSec.classList.remove('hidden');
      if (codeEl.value.includes('mainImage') || !codeEl.value.trim()) codeEl.value = DEFAULT_HTML;
      renderCreatorHtmlPreview();
    }
  }

  function renderCreatorVideoPreview() {
    stopCreatorShader();
    const stage = document.getElementById('creator-stage');
    if (!state.creator.previewUrl) {
      stage.innerHTML = `<div class="stage-empty">${esc(t('stage_placeholder'))}</div>`;
      return;
    }
    const isGif = (state.creator.fileName || '').toLowerCase().endsWith('.gif');
    stage.innerHTML = isGif
      ? `<img src="${esc(state.creator.previewUrl)}" alt="" />`
      : `<video src="${esc(state.creator.previewUrl)}" autoplay loop muted playsinline crossorigin="anonymous"></video>`;
  }

  function stopCreatorShader() {
    if (shaderAnimId) {
      cancelAnimationFrame(shaderAnimId);
      shaderAnimId = null;
    }
  }

  function renderCreatorShaderPreview() {
    stopCreatorShader();
    const stage = document.getElementById('creator-stage');
    stage.innerHTML = `<canvas id="creator-gl-canvas" width="640" height="360"></canvas>`;
    const canvas = document.getElementById('creator-gl-canvas');
    const gl = canvas.getContext('webgl', { preserveDrawingBuffer: true });
    if (!gl) return;

    const fragBody = document.getElementById('creator-code').value;
    const vertSrc = `attribute vec2 p; void main(){ gl_Position=vec4(p,0.0,1.0); }`;
    const fragSrc = `precision highp float; uniform vec2 iResolution; uniform float iTime; uniform vec2 iMouse;\n${fragBody}\nvoid main(){ vec4 c=vec4(0.0); mainImage(c, gl_FragCoord.xy); gl_FragColor=vec4(c.rgb,1.0); }`;

    const compile = (tp, src) => {
      const s = gl.createShader(tp);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      return gl.getShaderParameter(s, gl.COMPILE_STATUS) ? s : null;
    };
    const vs = compile(gl.VERTEX_SHADER, vertSrc);
    const fs = compile(gl.FRAGMENT_SHADER, fragSrc);
    if (!vs || !fs) return;

    const prog = gl.createProgram();
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    gl.useProgram(prog);

    const buf = gl.createBuffer();
    gl.bindBuffer(gl.ARRAY_BUFFER, buf);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 1, -1, -1, 1, -1, 1, 1, -1, 1, 1]), gl.STATIC_DRAW);
    const loc = gl.getAttribLocation(prog, 'p');
    gl.enableVertexAttribArray(loc);
    gl.vertexAttribPointer(loc, 2, gl.FLOAT, false, 0, 0);

    const uRes = gl.getUniformLocation(prog, 'iResolution');
    const uTime = gl.getUniformLocation(prog, 'iTime');
    const uMouse = gl.getUniformLocation(prog, 'iMouse');
    const start = performance.now();

    const loop = (now) => {
      if (!document.getElementById('creator-gl-canvas')) return;
      gl.viewport(0, 0, canvas.width, canvas.height);
      gl.uniform2f(uRes, canvas.width, canvas.height);
      gl.uniform1f(uTime, (now - start) / 1000);
      gl.uniform2f(uMouse, canvas.width * 0.5, canvas.height * 0.5);
      gl.drawArrays(gl.TRIANGLES, 0, 6);
      shaderAnimId = requestAnimationFrame(loop);
    };
    shaderAnimId = requestAnimationFrame(loop);
  }

  function renderCreatorHtmlPreview() {
    stopCreatorShader();
    const stage = document.getElementById('creator-stage');
    const iframe = document.createElement('iframe');
    iframe.setAttribute('sandbox', 'allow-scripts');
    iframe.srcdoc = document.getElementById('creator-code').value;
    stage.innerHTML = '';
    stage.appendChild(iframe);
  }

  function captureCreatorThumbnail() {
    const out = document.createElement('canvas');
    out.width = 640;
    out.height = 360;
    const ctx = out.getContext('2d');
    const v = document.querySelector('#creator-stage video');
    const glc = document.getElementById('creator-gl-canvas');
    if (v && v.readyState >= 2) {
      ctx.drawImage(v, 0, 0, 640, 360);
      state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.86);
      document.getElementById('creator-thumb-status').textContent = t('thumb_captured');
      showToast(t('thumb_captured'));
      return;
    }
    if (glc) {
      ctx.drawImage(glc, 0, 0, 640, 360);
      state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.88);
      document.getElementById('creator-thumb-status').textContent = t('thumb_captured');
      showToast(t('thumb_captured'));
      return;
    }
    showToast(t('stage_placeholder'), 'error');
  }

  async function buildFromCreator(alsoPublish) {
    if (!state.creator.thumbnailDataUrl && (state.creator.type === 'video' || state.creator.type === 'shader')) {
      try {
        const out = document.createElement('canvas');
        out.width = 640;
        out.height = 360;
        const ctx = out.getContext('2d');
        const v = document.querySelector('#creator-stage video');
        const glc = document.getElementById('creator-gl-canvas');
        if (v && v.readyState >= 2) {
          ctx.drawImage(v, 0, 0, 640, 360);
          state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.85);
        } else if (glc) {
          ctx.drawImage(glc, 0, 0, 640, 360);
          state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.85);
        }
      } catch (_) {}
    }

    const res = await invoke('create_wallpaper', {
      name: document.getElementById('creator-name').value.trim(),
      author: document.getElementById('creator-author').value.trim() || 'Fameboyq',
      description: document.getElementById('creator-desc').value.trim(),
      type: state.creator.type,
      tags: document.getElementById('creator-tags').value.split(',').map((s) => s.trim()).filter(Boolean),
      source_file_path: state.creator.filePath,
      shader_code: state.creator.type === 'shader' ? document.getElementById('creator-code').value : null,
      html_code: state.creator.type === 'html' ? document.getElementById('creator-code').value : null,
      thumbnail_data_url: state.creator.thumbnailDataUrl,
      resolution: document.getElementById('creator-res').value.trim() || '1920x1080',
      fps: parseInt(document.getElementById('creator-fps').value, 10) || 60,
      export_package: alsoPublish || document.getElementById('creator-export-pkg').checked,
    });

    const snap = await invoke('get_snapshot');
    applySnapshot(snap);
    state.selectedId = res.wallpaper.id;
    renderAll();

    if (alsoPublish) {
      const wp = res.wallpaper;
      const pubRes = await invoke('open_github_submission', {
        wallpaper_id: wp.id,
        name: wp.name,
        author: wp.author,
        type: wp.type,
        tags: wp.tags || [],
        description: wp.description || '',
      });
      showToast(pubRes.mode === 'direct_api' ? t('uploaded_ok') : t('upload_browser'));
    } else {
      showToast(res.wallpaper.name);
    }
    switchView('library');
  }

  function renderDisplays() {
    const stage = document.getElementById('monitor-stage');
    const list = document.getElementById('monitor-list');
    const target = state.playback?.monitor_target || 'primary';

    stage.innerHTML = state.monitors
      .map((m) => {
        const active = target === 'all' || target === String(m.id) || (target === 'primary' && m.is_primary);
        return `
          <button class="monitor-box ${active ? 'active' : ''}" data-mon="${m.id}">
            <span class="monitor-num">${m.id + 1}</span>
            <span>${esc(m.name)}</span>
            <span class="monitor-res">${m.width} × ${m.height}</span>
          </button>
        `;
      })
      .join('');

    list.innerHTML = state.monitors
      .map((m) => {
        const active = target === String(m.id) || (target === 'primary' && m.is_primary);
        return `
          <div class="monitor-card">
            <div>
              <div class="set-title">${esc(m.name)}</div>
              <div class="set-sub">${m.width}×${m.height} · (${m.x}, ${m.y})</div>
            </div>
            <button class="btn ${active ? 'btn-white' : 'btn-subtle'} btn-sm mon-btn" data-mon="${m.id}">
              ${active ? esc(t('mon_active')) : esc(t('mon_use'))}
            </button>
          </div>
        `;
      })
      .join('');

    const bind = (el) => {
      el.addEventListener('click', async () => {
        state.playback = await invoke('update_playback', { monitor_target: el.getAttribute('data-mon') });
        renderDisplays();
        renderInspector();
      });
    };
    stage.querySelectorAll('.monitor-box').forEach(bind);
    list.querySelectorAll('.mon-btn').forEach(bind);
  }

  function renderSettings() {
    const s = state.settings;
    if (!s) return;
    document.getElementById('set-auto-fs').checked = s.auto_pause_fullscreen;
    document.getElementById('set-auto-bat').checked = s.auto_pause_battery;
    document.getElementById('set-mute-fs').checked = s.mute_on_focus_loss;
    document.getElementById('set-mouse').checked = s.interactive_mouse;
    document.getElementById('set-autostart').checked = s.start_with_windows;
    document.getElementById('set-tray').checked = s.minimize_to_tray;
    document.getElementById('set-language').value = s.language || 'ru';
    document.getElementById('set-registry-url').value = s.workshop_registry_url || '';
    document.getElementById('set-github-repo').value = s.github_repo || 'Fameboyq/AetherEngine';
    document.getElementById('set-github-token').value = s.github_token || '';
    applyThemeAndFont();
  }

  async function persistSettings(next) {
    try {
      state.settings = await invoke('update_settings', next);
      applyThemeAndFont();
      applyTranslations();
      renderAll();
    } catch (e) {
      showToast(e.message, 'error');
    }
  }

  async function saveSettingsFromForm() {
    if (!state.settings) return;
    await persistSettings({
      ...state.settings,
      auto_pause_fullscreen: document.getElementById('set-auto-fs').checked,
      auto_pause_battery: document.getElementById('set-auto-bat').checked,
      mute_on_focus_loss: document.getElementById('set-mute-fs').checked,
      interactive_mouse: document.getElementById('set-mouse').checked,
      start_with_windows: document.getElementById('set-autostart').checked,
      minimize_to_tray: document.getElementById('set-tray').checked,
      language: document.getElementById('set-language').value,
      workshop_registry_url: document.getElementById('set-registry-url').value.trim(),
      github_repo: document.getElementById('set-github-repo').value.trim() || 'Fameboyq/AetherEngine',
      github_token: document.getElementById('set-github-token').value.trim(),
    });
  }

  function bindEvents() {
    document.querySelectorAll('[data-drag="true"]').forEach((el) => {
      el.addEventListener('mousedown', (e) => {
        if (e.button === 0 && e.detail === 1) invoke('win_drag');
      });
      el.addEventListener('dblclick', () => invoke('win_toggle_max'));
    });
    document.getElementById('win-min').addEventListener('click', () => invoke('win_minimize'));
    document.getElementById('win-max').addEventListener('click', () => invoke('win_toggle_max'));
    document.getElementById('win-close').addEventListener('click', () => invoke('win_close'));

    document.querySelectorAll('.rail-btn[data-view]').forEach((btn) => {
      btn.addEventListener('click', () => {
        closeAllMenus();
        switchView(btn.getAttribute('data-view'));
      });
    });

    // Antigravity dropdown toggles
    const toggleMenu = (menuId) => (e) => {
      e.stopPropagation();
      const target = document.getElementById(menuId);
      const wasHidden = target.classList.contains('hidden');
      closeAllMenus();
      if (wasHidden) target.classList.remove('hidden');
    };
    document.getElementById('btn-rail-theme').addEventListener('click', toggleMenu('rail-theme-menu'));
    document.getElementById('dd-theme-trigger').addEventListener('click', toggleMenu('dd-theme-menu'));
    document.getElementById('dd-font-trigger').addEventListener('click', toggleMenu('dd-font-menu'));
    window.addEventListener('click', closeAllMenus);

    window.addEventListener('keydown', (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        if (state.view === 'workshop') document.getElementById('workshop-search').focus();
        else {
          switchView('library');
          document.getElementById('library-search').focus();
        }
      } else if (e.key === 'Escape') {
        closeAllMenus();
        closeUrlModal();
      }
    });

    document.getElementById('btn-quick-lang').addEventListener('click', async () => {
      if (!state.settings) return;
      document.getElementById('set-language').value = lang() === 'ru' ? 'en' : 'ru';
      await saveSettingsFromForm();
    });

    document.getElementById('dock-btn-pause').addEventListener('click', async () => {
      if (!state.playback) return;
      state.playback = await invoke('update_playback', { paused_manual: !state.playback.paused_manual });
      renderStatusBar();
    });
    document.getElementById('dock-btn-mute').addEventListener('click', async () => {
      if (!state.playback) return;
      const muted = !state.playback.muted;
      const volume = !muted && state.playback.volume < 0.05 ? 0.5 : state.playback.volume;
      state.playback = await invoke('update_playback', { muted, volume });
      renderStatusBar();
      syncInspectorControls();
    });
    document.getElementById('dock-btn-stop').addEventListener('click', async () => {
      state.playback = await invoke('stop_wallpaper');
      renderStatusBar();
      renderLibraryGrid();
      renderInspector();
    });

    document.querySelectorAll('#library-type-filter .tab-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('#library-type-filter .tab-btn').forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        state.libraryFilter = btn.getAttribute('data-filter');
        renderLibraryGrid();
      });
    });
    document.getElementById('library-search').addEventListener('input', (e) => {
      state.libraryQuery = e.target.value;
      renderLibraryGrid();
    });
    document.getElementById('btn-import-file').addEventListener('click', async () => {
      try {
        const res = await invoke('pick_import_file');
        if (res && res.cancelled) return;
        const snap = await invoke('get_snapshot');
        applySnapshot(snap);
        state.selectedId = res.id;
        renderAll();
        showToast(res.name);
      } catch (e) {
        showToast(e.message, 'error');
      }
    });

    document.getElementById('insp-btn-apply').addEventListener('click', () => {
      if (state.selectedId) applyWallpaperById(state.selectedId);
    });
    document.getElementById('insp-monitor-select').addEventListener('change', async (e) => {
      state.playback = await invoke('update_playback', { monitor_target: e.target.value });
      renderDisplays();
    });
    document.getElementById('insp-speed').addEventListener('input', async (e) => {
      const val = parseFloat(e.target.value);
      document.getElementById('insp-speed-val').textContent = `${val.toFixed(2)}×`;
      state.playback = await invoke('update_playback', { speed: val });
    });
    document.getElementById('insp-volume').addEventListener('input', async (e) => {
      const pct = parseInt(e.target.value, 10);
      document.getElementById('insp-vol-val').textContent = `${pct}%`;
      state.playback = await invoke('update_playback', { volume: pct / 100, muted: pct === 0 });
      renderStatusBar();
    });
    document.querySelectorAll('#insp-fit-group .tab-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        state.playback = await invoke('update_playback', { fit_mode: btn.getAttribute('data-fit') });
        syncInspectorControls();
      });
    });
    document.getElementById('insp-btn-export').addEventListener('click', async () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      if (!wp) return;
      try {
        const res = await invoke('export_wallpaper', { wallpaper_id: wp.id, name: wp.name });
        if (res && !res.cancelled) showToast(`.aether → ${res.path}`);
      } catch (e) {
        showToast(e.message, 'error');
      }
    });
    document.getElementById('insp-btn-share').addEventListener('click', async () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      if (!wp) return;
      try {
        const res = await invoke('open_github_submission', {
          wallpaper_id: wp.id,
          name: wp.name,
          author: wp.author,
          type: wp.type,
          tags: wp.tags || [],
          description: wp.description || '',
        });
        showToast(res.mode === 'direct_api' ? t('uploaded_ok') : t('upload_browser'));
      } catch (e) {
        showToast(e.message, 'error');
      }
    });
    document.getElementById('insp-btn-folder').addEventListener('click', () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      invoke('open_folder', { path: wp ? wp.dir_path : null });
    });
    document.getElementById('insp-btn-delete').addEventListener('click', async () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      if (!wp) return;
      try {
        await invoke('delete_wallpaper', { wallpaper_id: wp.id });
        const snap = await invoke('get_snapshot');
        applySnapshot(snap);
        lastPreviewId = null;
        renderAll();
      } catch (e) {
        showToast(e.message, 'error');
      }
    });

    document.getElementById('workshop-search').addEventListener('input', (e) => {
      state.workshopQuery = e.target.value;
      renderWorkshopGrid();
    });
    document.querySelectorAll('#workshop-tag-bar .tab-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('#workshop-tag-bar .tab-btn').forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        state.workshopTag = btn.getAttribute('data-tag');
        renderWorkshopGrid();
      });
    });
    document.getElementById('btn-refresh-workshop').addEventListener('click', loadWorkshop);
    document.getElementById('btn-ws-go-create').addEventListener('click', () => switchView('create'));
    document.getElementById('btn-open-url-modal').addEventListener('click', openUrlModal);
    document.getElementById('modal-url-close').addEventListener('click', closeUrlModal);
    document.getElementById('modal-url-cancel').addEventListener('click', closeUrlModal);
    document.getElementById('modal-url-submit').addEventListener('click', async () => {
      const url = document.getElementById('modal-url-input').value.trim();
      if (!url) return;
      const btn = document.getElementById('modal-url-submit');
      btn.disabled = true;
      try {
        const item = await invoke('install_from_url', { url });
        closeUrlModal();
        const snap = await invoke('get_snapshot');
        applySnapshot(snap);
        state.selectedId = item.id;
        renderAll();
        switchView('library');
        showToast(item.name);
      } catch (err) {
        showToast(err.message, 'error');
      } finally {
        btn.disabled = false;
      }
    });

    document.querySelectorAll('#creator-type-tabs .tab-btn').forEach((btn) => {
      btn.addEventListener('click', () => switchCreatorType(btn.getAttribute('data-ctype')));
    });
    document.getElementById('btn-creator-pick-file').addEventListener('click', async () => {
      try {
        const res = await invoke('pick_creator_media', { kind: state.creator.type });
        if (res && res.cancelled) return;
        state.creator.filePath = res.path;
        state.creator.fileName = res.name;
        state.creator.previewUrl = res.preview_url;
        document.getElementById('creator-file-name').textContent = res.name;
        if (!document.getElementById('creator-name').value.trim()) {
          document.getElementById('creator-name').value = res.name.replace(/\.[^.]+$/, '').replace(/[_-]+/g, ' ');
        }
        if (state.creator.type === 'video') renderCreatorVideoPreview();
      } catch (e) {
        showToast(e.message, 'error');
      }
    });
    let codeTimer = null;
    document.getElementById('creator-code').addEventListener('input', () => {
      clearTimeout(codeTimer);
      codeTimer = setTimeout(() => {
        if (state.creator.type === 'shader') renderCreatorShaderPreview();
        else if (state.creator.type === 'html') renderCreatorHtmlPreview();
      }, 260);
    });
    document.getElementById('btn-capture-thumb').addEventListener('click', captureCreatorThumbnail);
    document.getElementById('btn-creator-build').addEventListener('click', async () => {
      const btn = document.getElementById('btn-creator-build');
      btn.disabled = true;
      try { await buildFromCreator(false); } catch (e) { showToast(e.message, 'error'); } finally { btn.disabled = false; }
    });
    document.getElementById('btn-creator-build-upload').addEventListener('click', async () => {
      const btn = document.getElementById('btn-creator-build-upload');
      btn.disabled = true;
      try { await buildFromCreator(true); } catch (e) { showToast(e.message, 'error'); } finally { btn.disabled = false; }
    });
    document.getElementById('btn-creator-open-exports').addEventListener('click', () => {
      invoke('open_folder', { kind: 'exports' });
    });

    document.getElementById('btn-span-all').addEventListener('click', async () => {
      state.playback = await invoke('update_playback', { monitor_target: 'all' });
      renderDisplays();
      renderInspector();
    });

    ['set-auto-fs', 'set-auto-bat', 'set-mute-fs', 'set-mouse', 'set-autostart', 'set-tray', 'set-language'].forEach(
      (id) => document.getElementById(id).addEventListener('change', saveSettingsFromForm)
    );
    document.getElementById('btn-save-registry').addEventListener('click', async () => {
      await saveSettingsFromForm();
      loadWorkshop();
      showToast(t('btn_save'));
    });
    document.getElementById('btn-open-wp-folder').addEventListener('click', () => invoke('open_folder', {}));
  }

  function switchView(viewName) {
    state.view = viewName;
    document.querySelectorAll('.rail-btn[data-view]').forEach((b) => {
      const active = b.getAttribute('data-view') === viewName;
      b.classList.toggle('active', active);
      b.setAttribute('aria-selected', String(active));
    });
    document.querySelectorAll('.view').forEach((v) => {
      v.classList.toggle('active', v.id === `view-${viewName}`);
    });
    if (viewName !== 'create') stopCreatorShader();
    else if (state.creator.type === 'shader') renderCreatorShaderPreview();
  }

  function openUrlModal() {
    document.getElementById('modal-url').classList.remove('hidden');
    const inp = document.getElementById('modal-url-input');
    inp.value = '';
    setTimeout(() => inp.focus(), 20);
  }

  function closeUrlModal() {
    document.getElementById('modal-url').classList.add('hidden');
  }

  function showToast(msg, type = 'info') {
    const stack = document.getElementById('toast-stack');
    const el = document.createElement('div');
    el.className = `toast ${type}`;
    el.textContent = msg;
    stack.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transition = 'opacity 160ms ease';
      setTimeout(() => el.remove(), 180);
    }, 3000);
  }

  function formatBytes(bytes) {
    if (!bytes || bytes < 1024) return `${bytes || 0} B`;
    if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }

  function formatCount(n) {
    if (!n) return '0';
    if (n >= 1000) return `${(n / 1000).toFixed(1)}k`;
    return String(n);
  }

  function esc(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  window.addEventListener('DOMContentLoaded', init);
})();
