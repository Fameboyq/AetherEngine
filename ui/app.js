(() => {
  // =========================================================================
  // IPC Bridge (Rust <-> Studio WebView2)
  // =========================================================================
  const pendingCalls = new Map();
  let callSeq = 1;

  function invoke(action, payload = {}) {
    return new Promise((resolve, reject) => {
      const id = String(callSeq++);
      pendingCalls.set(id, { resolve, reject });
      if (window.ipc && typeof window.ipc.postMessage === 'function') {
        window.ipc.postMessage(JSON.stringify({ id, action, payload }));
      } else {
        reject(new Error('IPC bridge unavailable'));
      }
    });
  }

  window.__aetherOnResponse = (msg) => {
    const entry = pendingCalls.get(msg.id);
    if (!entry) return;
    pendingCalls.delete(msg.id);
    if (msg.ok) entry.resolve(msg.data);
    else entry.reject(new Error(msg.error || 'Unknown engine error'));
  };

  window.__aetherOnEvent = (packet) => {
    if (!packet) return;
    if (packet.event === 'telemetry' && packet.data) {
      state.telemetry = packet.data.telemetry;
      state.playback = packet.data.playback;
      renderEngineDock();
      syncInspectorControls();
    }
  };

  // =========================================================================
  // Localization (RU / EN)
  // =========================================================================
  const I18N = {
    ru: {
      nav_library: 'Мои обои',
      nav_workshop: 'Мастерская',
      nav_create: 'Создать',
      nav_displays: 'Мониторы',
      nav_settings: 'Настройки',
      badge_open: 'OPEN',
      filter_all: 'Все',
      filter_video: 'Видео',
      filter_shader: 'Шейдеры',
      btn_import: 'Импорт',
      btn_apply: 'Применить на рабочий стол',
      btn_applied: 'Активно на рабочем столе',
      lbl_monitor: 'Монитор',
      lbl_speed: 'Скорость',
      lbl_volume: 'Громкость видео',
      lbl_fit: 'Масштабирование',
      fit_cover: 'Заполнить',
      fit_contain: 'Вписать',
      fit_stretch: 'Растянуть',
      btn_export_pkg: 'Экспорт .aether',
      btn_share_ws: 'В мастерскую',
      btn_install_url: 'По ссылке',
      btn_upload_yours: 'Загрузить свои',
      ws_eyebrow: 'OPEN-SOURCE WORKSHOP',
      ws_banner_title: 'Скачивайте обои сообщества и делитесь своими',
      ws_banner_desc: 'Без подписок и рекламы. Устанавливайте видео, GLSL-шейдеры и интерактивные сцены в один клик — или упакуйте свой проект в .aether и отправьте в каталог GitHub.',
      btn_refresh: 'Обновить каталог',
      create_title: 'Создать и поделиться',
      btn_publish_github: 'Опубликовать в GitHub Workshop',
      lbl_wp_type: 'Тип обоев',
      ctype_video: 'Видео / GIF',
      ctype_shader: 'GLSL Шейдер',
      lbl_source_file: 'Исходный файл',
      dropzone_empty: 'Файл не выбран (.mp4, .webm, .gif)',
      dropzone_hint: 'Поддерживается 4K 60 FPS аппаратное декодирование',
      btn_choose_file: 'Выбрать файл',
      lbl_code: 'Исходный код (GLSL / HTML)',
      lbl_name: 'Название',
      lbl_author: 'Автор',
      lbl_desc: 'Описание',
      lbl_tags: 'Теги (через запятую)',
      lbl_resolution: 'Разрешение',
      chk_export_pkg: 'Сразу собрать портативный пакет .aether для отправки друзьям и в Мастерскую',
      btn_build_save: 'Создать и добавить в библиотеку',
      btn_open_exports: 'Папка экспортов',
      lbl_live_preview: 'Предпросмотр',
      btn_capture_thumb: 'Снять кадр на обложку',
      stage_placeholder: 'Выберите видео или напишите шейдер для живого предпросмотра',
      thumb_auto: 'Обложка: авто-генерация',
      thumb_captured: 'Обложка: кадр захвачен ✓',
      how_share_title: 'Как поделиться обоями',
      how_share_1: 'Создайте пакет .aether — в нём уже упакованы медиа, превью и manifest.json.',
      how_share_2: 'Отправьте файл другу в Telegram/Discord — он просто нажмёт «Импорт».',
      how_share_3: 'Или нажмите «Опубликовать в GitHub Workshop», чтобы обои появились у всех пользователей.',
      btn_span_all: 'Растянуть на все мониторы',
      set_perf_title: 'Производительность и автопауза',
      set_fs_title: 'Автопауза в играх и полноэкранных окнах',
      set_fs_desc: 'Мгновенно замораживает рендер обоев (0% GPU/CPU) при запуске любой игры или видео на весь экран.',
      set_bat_title: 'Энергосбережение от батареи',
      set_bat_desc: 'Приостанавливает анимацию на ноутбуке при отключении зарядки.',
      set_mute_title: 'Глушить звук обоев в полноэкранном режиме',
      set_mute_desc: 'Автоматически отключает аудио дорожку обоев, когда открыта игра или фильм.',
      set_mouse_title: 'Интерактивная реакция на курсор',
      set_mouse_desc: 'Передаёт позицию мыши на рабочем столе в WebGL-шейдеры и HTML-сцены.',
      set_sys_title: 'Система и интерфейс',
      set_autostart_title: 'Запускать вместе с Windows',
      set_autostart_desc: 'Тихий запуск в системный трей при входе в систему.',
      set_tray_title: 'Сворачивать в трей при закрытии',
      set_tray_desc: 'Обои продолжат работать на фоне при закрытии окна студии.',
      set_lang_title: 'Язык интерфейса / Interface Language',
      set_lang_desc: 'Мгновенное переключение между русским и английским.',
      set_ws_title: 'Реестр Мастерской (GitHub)',
      set_reg_url: 'URL каталога catalog.json',
      btn_save: 'Сохранить',
      set_folder_title: 'Локальная папка обоев',
      btn_open_folder: 'Открыть папку',
      modal_url_title: 'Установить обои по ссылке',
      modal_url_desc: 'Вставьте прямую ссылку на .aether пакет, .mp4, .webm или .glsl файл (например, из GitHub Releases).',
      btn_cancel: 'Отмена',
      btn_download_install: 'Скачать и установить',
      status_live: 'Активно',
      status_paused_fs: 'Пауза · Игра',
      status_paused_bat: 'Пауза · Батарея',
      status_paused_manual: 'На паузе',
      status_idle: 'Остановлено',
      ws_install: 'Установить',
      ws_installing: 'Загрузка...',
      ws_installed: 'Установлено',
      ws_live: 'GitHub · Онлайн',
      ws_curated: 'Каталог сообщества',
      search_lib_ph: 'Поиск обоев... (Ctrl+K)',
      search_ws_ph: 'Поиск в мастерской...',
      empty_lib_title: 'Ничего не найдено',
      empty_lib_desc: 'Попробуйте изменить фильтр или импортируйте своё видео / .aether пакет.',
      all_monitors: 'Все мониторы (растянуть)',
      primary_monitor: 'Основной монитор',
    },
    en: {
      nav_library: 'Library',
      nav_workshop: 'Workshop',
      nav_create: 'Create',
      nav_displays: 'Displays',
      nav_settings: 'Settings',
      badge_open: 'OPEN',
      filter_all: 'All',
      filter_video: 'Video',
      filter_shader: 'Shaders',
      btn_import: 'Import',
      btn_apply: 'Apply to Desktop',
      btn_applied: 'Active on Desktop',
      lbl_monitor: 'Display',
      lbl_speed: 'Playback Speed',
      lbl_volume: 'Video Volume',
      lbl_fit: 'Fit Mode',
      fit_cover: 'Cover',
      fit_contain: 'Contain',
      fit_stretch: 'Stretch',
      btn_export_pkg: 'Export .aether',
      btn_share_ws: 'Share to Workshop',
      btn_install_url: 'Install URL',
      btn_upload_yours: 'Upload Yours',
      ws_eyebrow: 'OPEN-SOURCE WORKSHOP',
      ws_banner_title: 'Download community wallpapers & share your own',
      ws_banner_desc: 'Zero paywalls, zero bloat. Install videos, GLSL shaders and interactive scenes in 1 click — or pack your creation into .aether and publish to GitHub.',
      btn_refresh: 'Refresh Catalog',
      create_title: 'Create & Share',
      btn_publish_github: 'Publish to GitHub Workshop',
      lbl_wp_type: 'Wallpaper Type',
      ctype_video: 'Video / GIF',
      ctype_shader: 'GLSL Shader',
      lbl_source_file: 'Source File',
      dropzone_empty: 'No file selected (.mp4, .webm, .gif)',
      dropzone_hint: 'Hardware-accelerated 4K 60 FPS playback supported',
      btn_choose_file: 'Choose File',
      lbl_code: 'Source Code (GLSL / HTML)',
      lbl_name: 'Title',
      lbl_author: 'Author',
      lbl_desc: 'Description',
      lbl_tags: 'Tags (comma separated)',
      lbl_resolution: 'Resolution',
      chk_export_pkg: 'Also build a portable .aether package ready to share with friends & Workshop',
      btn_build_save: 'Create & Add to Library',
      btn_open_exports: 'Exports Folder',
      lbl_live_preview: 'Live Preview',
      btn_capture_thumb: 'Capture Frame Thumbnail',
      stage_placeholder: 'Pick a video or write a shader for live preview',
      thumb_auto: 'Thumbnail: auto-generated',
      thumb_captured: 'Thumbnail: frame captured ✓',
      how_share_title: 'How Sharing Works',
      how_share_1: 'Build a .aether package — it bundles your media, preview thumbnail and manifest.json.',
      how_share_2: 'Send the file to a friend on Telegram/Discord — they click Import and it works instantly.',
      how_share_3: 'Or click Publish to GitHub Workshop to make it available to every AetherEngine user.',
      btn_span_all: 'Span Across All Displays',
      set_perf_title: 'Performance & Auto-Pause',
      set_fs_title: 'Auto-pause on fullscreen games & apps',
      set_fs_desc: 'Instantly freezes rendering (0% GPU/CPU) whenever any game or fullscreen app is active.',
      set_bat_title: 'Battery saver pause',
      set_bat_desc: 'Automatically pauses live wallpapers when running on laptop battery.',
      set_mute_title: 'Mute wallpaper audio in fullscreen',
      set_mute_desc: 'Automatically silences video wallpapers while gaming or watching fullscreen video.',
      set_mouse_title: 'Interactive desktop cursor tracking',
      set_mouse_desc: 'Forwards smooth desktop cursor coordinates to WebGL shaders and HTML scenes.',
      set_sys_title: 'System & Interface',
      set_autostart_title: 'Start with Windows',
      set_autostart_desc: 'Launch silently into the system tray on Windows sign-in.',
      set_tray_title: 'Minimize to tray on close',
      set_tray_desc: 'Keep your live wallpaper running when closing the Studio window.',
      set_lang_title: 'Interface Language / Язык',
      set_lang_desc: 'Switch instantly between English and Russian.',
      set_ws_title: 'Workshop Registry (GitHub)',
      set_reg_url: 'Catalog JSON URL',
      btn_save: 'Save',
      set_folder_title: 'Local Wallpapers Folder',
      btn_open_folder: 'Open Folder',
      modal_url_title: 'Install Wallpaper from URL',
      modal_url_desc: 'Paste a direct link to a .aether package, .mp4, .webm, or .glsl file (e.g. GitHub Releases).',
      btn_cancel: 'Cancel',
      btn_download_install: 'Download & Install',
      status_live: 'Live',
      status_paused_fs: 'Paused · Game',
      status_paused_bat: 'Paused · Battery',
      status_paused_manual: 'Paused',
      status_idle: 'Idle',
      ws_install: 'Install',
      ws_installing: 'Installing...',
      ws_installed: 'Installed',
      ws_live: 'GitHub · Live',
      ws_curated: 'Community Catalog',
      search_lib_ph: 'Search library... (Ctrl+K)',
      search_ws_ph: 'Search workshop...',
      empty_lib_title: 'No wallpapers match',
      empty_lib_desc: 'Try clearing your filter or import a local video or .aether package.',
      all_monitors: 'All Displays (Span)',
      primary_monitor: 'Primary Display',
    },
  };

  function t(key) {
    const lang = state.settings?.language === 'en' ? 'en' : 'ru';
    return (I18N[lang] && I18N[lang][key]) || I18N.en[key] || key;
  }

  // =========================================================================
  // App State
  // =========================================================================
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
    workshopLive: false,
    workshopTag: 'all',
    workshopQuery: '',
    installingWsIds: new Set(),
    creator: {
      type: 'video',
      filePath: null,
      fileName: null,
      previewUrl: null,
      thumbnailDataUrl: null,
    },
  };

  const DEFAULT_SHADER_TEMPLATE = `void mainImage(out vec4 fragColor, in vec2 fragCoord) {
    vec2 uv = (fragCoord - 0.5 * iResolution.xy) / iResolution.y;
    vec2 m = (iMouse.xy - 0.5 * iResolution.xy) / iResolution.y;
    float t = iTime * 0.6;
    float d = length(uv - m * 0.4);
    float rings = sin(d * 18.0 - t * 3.0) * 0.5 + 0.5;
    vec3 col = mix(vec3(0.03, 0.04, 0.07), vec3(0.22, 0.74, 0.97), rings * exp(-d * 1.8));
    col += vec3(0.20, 0.83, 0.60) * exp(-d * 4.0) * 0.4;
    fragColor = vec4(col, 1.0);
}`;

  const DEFAULT_HTML_TEMPLATE = `<!doctype html>
<html><head><meta charset="utf-8"><style>
html,body,canvas{margin:0;width:100vw;height:100vh;overflow:hidden;background:#080B10;display:block}
</style></head><body>
<canvas id="c"></canvas>
<script>
const c=document.getElementById('c'),x=c.getContext('2d');
let t=0; function r(){c.width=innerWidth;c.height=innerHeight;} onresize=r; r();
(function f(){ requestAnimationFrame(f); if(window.__aetherPaused)return; t+=0.016*(window.__aetherSpeed||1);
x.fillStyle='#080B10'; x.fillRect(0,0,c.width,c.height);
const g=x.createRadialGradient(c.width/2+Math.sin(t)*140,c.height/2,20,c.width/2,c.height/2,480);
g.addColorStop(0,'rgba(56,189,248,0.38)'); g.addColorStop(1,'rgba(8,11,16,0)');
x.fillStyle=g; x.fillRect(0,0,c.width,c.height); })();
</script></body></html>`;

  // =========================================================================
  // Bootstrap
  // =========================================================================
  async function init() {
    bindUIEvents();
    document.getElementById('creator-code').value = DEFAULT_SHADER_TEMPLATE;

    try {
      const snap = await invoke('get_snapshot');
      applySnapshot(snap);
      applyTranslations();
      renderAll();
    } catch (err) {
      showToast('Init error: ' + err.message, 'error');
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
        state.playback?.wallpaper_id ||
        (state.wallpapers[0] ? state.wallpapers[0].id : null);
    }
  }

  function applyTranslations() {
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.getAttribute('data-i18n');
      if (key) el.textContent = t(key);
    });
    document.getElementById('library-search').placeholder = t('search_lib_ph');
    document.getElementById('workshop-search').placeholder = t('search_ws_ph');
    document.getElementById('btn-quick-lang').textContent =
      state.settings?.language === 'en' ? 'EN' : 'RU';
  }

  function renderAll() {
    document.getElementById('nav-count-library').textContent = String(state.wallpapers.length);
    document.getElementById('nav-count-monitors').textContent = String(state.monitors.length);
    renderEngineDock();
    renderLibraryGrid();
    renderInspector();
    renderDisplays();
    renderSettings();
    if (state.workshopCatalog) renderWorkshopGrid();
  }

  // =========================================================================
  // Engine Status Dock
  // =========================================================================
  function renderEngineDock() {
    const dot = document.getElementById('engine-status-dot');
    const lbl = document.getElementById('engine-status-text');
    const ram = document.getElementById('engine-ram-metric');
    const nameEl = document.getElementById('dock-active-name');
    const pauseBtn = document.getElementById('dock-btn-pause');
    const muteBtn = document.getElementById('dock-btn-mute');

    const pb = state.playback;
    const tel = state.telemetry;
    if (tel) ram.textContent = `${tel.memory_mb.toFixed(1)} MB`;

    const activeWp = state.wallpapers.find((w) => w.id === pb?.wallpaper_id);
    nameEl.textContent = activeWp ? activeWp.name : '—';
    nameEl.title = activeWp ? activeWp.name : '';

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

    pauseBtn.classList.toggle('active', Boolean(pb?.paused_manual));
    muteBtn.classList.toggle('active', Boolean(pb && !pb.muted));
  }

  // =========================================================================
  // Library View & Inspector
  // =========================================================================
  function renderLibraryGrid() {
    const grid = document.getElementById('library-grid');
    const q = state.libraryQuery.trim().toLowerCase();
    const filtered = state.wallpapers.filter((w) => {
      if (state.libraryFilter !== 'all' && w.type !== state.libraryFilter) return false;
      if (!q) return true;
      return (
        w.name.toLowerCase().includes(q) ||
        w.author.toLowerCase().includes(q) ||
        (w.tags || []).some((tg) => tg.toLowerCase().includes(q))
      );
    });

    if (filtered.length === 0) {
      grid.innerHTML = `<div class="empty-state"><h3>${esc(t('empty_lib_title'))}</h3><p>${esc(t('empty_lib_desc'))}</p></div>`;
      return;
    }

    grid.innerHTML = filtered
      .map((w) => {
        const isSelected = w.id === state.selectedId;
        const isActive = state.playback?.wallpaper_id === w.id;
        return `
          <article class="wp-card ${isSelected ? 'selected' : ''}" role="listitem" tabindex="0" data-id="${esc(w.id)}">
            <div class="wp-thumb-wrap">
              <img src="${esc(w.thumbnail_url)}" alt="${esc(w.name)}" loading="lazy" />
              <div class="wp-badges">
                <span class="type-badge">${esc(w.type)}</span>
                ${isActive ? '<span class="active-pill">LIVE</span>' : ''}
              </div>
            </div>
            <div class="wp-card-body">
              <div class="wp-card-title">${esc(w.name)}</div>
              <div class="wp-card-meta">
                <span>${esc(w.author)}</span>
                <span class="wp-card-res">${esc(w.resolution)}</span>
              </div>
            </div>
          </article>
        `;
      })
      .join('');

    grid.querySelectorAll('.wp-card').forEach((card) => {
      const id = card.getAttribute('data-id');
      card.addEventListener('click', () => {
        state.selectedId = id;
        renderLibraryGrid();
        renderInspector();
      });
      card.addEventListener('dblclick', () => applyWallpaperById(id));
      card.addEventListener('keydown', (e) => {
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

    document.getElementById('insp-type-badge').textContent = wp.type.toUpperCase();
    document.getElementById('insp-title').textContent = wp.name;
    document.getElementById('insp-author').textContent = `by ${wp.author}`;
    document.getElementById('insp-desc').textContent = wp.description || '';
    document.getElementById('insp-res').textContent = wp.resolution;
    document.getElementById('insp-fps').textContent = `${wp.fps} FPS`;
    document.getElementById('insp-size').textContent = formatBytes(wp.file_size_bytes || 0);

    const isActive = state.playback?.wallpaper_id === wp.id;
    const applyBtn = document.getElementById('insp-btn-apply');
    applyBtn.textContent = isActive ? t('btn_applied') : t('btn_apply');

    // Only rebuild live iframe/video preview when selected wallpaper actually changes
    if (lastPreviewId !== wp.id) {
      lastPreviewId = wp.id;
      const previewEl = document.getElementById('inspector-preview');
      if (wp.type === 'video' && !wp.entry.toLowerCase().endsWith('.gif')) {
        previewEl.innerHTML = `<video src="${esc(wp.entry_url)}" autoplay loop muted playsinline></video>`;
      } else {
        previewEl.innerHTML = `<iframe src="http://aether.localhost/player?id=${encodeURIComponent(wp.id)}&muted=true&speed=1" sandbox="allow-scripts allow-same-origin"></iframe>`;
      }
    }

    // Monitor dropdown
    const monSelect = document.getElementById('insp-monitor-select');
    const target = state.playback?.monitor_target || 'primary';
    const opts = [
      `<option value="primary" ${target === 'primary' ? 'selected' : ''}>${esc(t('primary_monitor'))}</option>`,
      ...state.monitors.map(
        (m) =>
          `<option value="${m.id}" ${target === String(m.id) ? 'selected' : ''}>${esc(m.name)} (${m.width}×${m.height})</option>`
      ),
      `<option value="all" ${target === 'all' ? 'selected' : ''}>${esc(t('all_monitors'))}</option>`,
    ];
    monSelect.innerHTML = opts.join('');

    syncInspectorControls();
  }

  function syncInspectorControls() {
    const pb = state.playback;
    if (!pb) return;
    document.getElementById('insp-speed').value = String(pb.speed);
    document.getElementById('insp-speed-val').textContent = `${Number(pb.speed).toFixed(2)}x`;

    const volPct = Math.round((pb.muted ? 0 : pb.volume) * 100);
    document.getElementById('insp-volume').value = String(volPct);
    document.getElementById('insp-vol-val').textContent = `${volPct}%`;

    document.querySelectorAll('#insp-fit-group .seg-btn').forEach((btn) => {
      btn.classList.toggle('active', btn.getAttribute('data-fit') === pb.fit_mode);
    });
  }

  async function applyWallpaperById(wpId) {
    try {
      const monitorTarget = document.getElementById('insp-monitor-select')?.value || 'primary';
      const pb = await invoke('apply_wallpaper', {
        wallpaper_id: wpId,
        monitor_target: monitorTarget,
      });
      state.playback = pb;
      renderEngineDock();
      renderLibraryGrid();
      renderInspector();
      const wp = state.wallpapers.find((w) => w.id === wpId);
      showToast(`${wp ? wp.name : 'Wallpaper'} → Desktop`, 'success');
    } catch (e) {
      showToast(e.message, 'error');
    }
  }

  // =========================================================================
  // Community Workshop View
  // =========================================================================
  async function loadWorkshop() {
    const grid = document.getElementById('workshop-grid');
    grid.innerHTML = `<div class="empty-state"><h3>Loading Workshop...</h3></div>`;
    try {
      const res = await invoke('fetch_workshop');
      state.workshopCatalog = res.catalog;
      state.workshopLive = Boolean(res.is_live);
      const badge = document.getElementById('workshop-sync-badge');
      badge.textContent = state.workshopLive ? t('ws_live') : t('ws_curated');
      badge.classList.toggle('live', state.workshopLive);
      renderWorkshopGrid();
    } catch (e) {
      grid.innerHTML = `<div class="empty-state"><h3>Workshop unavailable</h3><p>${esc(e.message)}</p></div>`;
    }
  }

  function renderWorkshopGrid() {
    const grid = document.getElementById('workshop-grid');
    const items = state.workshopCatalog?.items || [];
    const q = state.workshopQuery.trim().toLowerCase();

    const filtered = items.filter((item) => {
      if (state.workshopTag !== 'all') {
        const hasTag = (item.tags || []).some(
          (tg) => tg.toLowerCase() === state.workshopTag.toLowerCase()
        );
        if (!hasTag && item.type.toLowerCase() !== state.workshopTag.toLowerCase()) return false;
      }
      if (!q) return true;
      return (
        item.name.toLowerCase().includes(q) ||
        item.author.toLowerCase().includes(q) ||
        item.description.toLowerCase().includes(q) ||
        (item.tags || []).some((tg) => tg.toLowerCase().includes(q))
      );
    });

    if (filtered.length === 0) {
      grid.innerHTML = `<div class="empty-state"><h3>${esc(t('empty_lib_title'))}</h3><p>${esc(t('ws_banner_desc'))}</p></div>`;
      return;
    }

    grid.innerHTML = filtered
      .map((item) => {
        const installed = state.wallpapers.some((w) => w.id === item.id);
        const busy = state.installingWsIds.has(item.id);
        const accent = item.preview_accent || '#38BDF8';
        const thumbMarkup = item.thumbnail_url
          ? `<img src="${esc(item.thumbnail_url)}" alt="${esc(item.name)}" loading="lazy" />`
          : `<div style="width:100%;height:100%;background:radial-gradient(circle at 32% 38%, ${esc(accent)}44, #070A10 72%);display:flex;align-items:center;justify-content:center;font-family:var(--font-mono);font-size:12px;color:${esc(accent)};letter-spacing:0.12em;">${esc(item.type.toUpperCase())} · ${esc(item.resolution)}</div>`;

        return `
          <article class="ws-card" role="listitem">
            <div class="ws-thumb">
              ${thumbMarkup}
              <div class="wp-badges">
                <span class="type-badge">${esc(item.type)}</span>
                ${item.featured ? '<span class="active-pill">FEATURED</span>' : ''}
              </div>
            </div>
            <div class="ws-card-body">
              <div class="ws-title-row">
                <div>
                  <h3>${esc(item.name)}</h3>
                  <div class="ws-author">by ${esc(item.author)}</div>
                </div>
              </div>
              <p class="ws-desc">${esc(item.description)}</p>
              <div class="ws-footer">
                <div class="ws-stats">
                  <span>↓ ${formatCount(item.downloads)}</span>
                  <span>♥ ${formatCount(item.likes)}</span>
                  <span>${item.size_mb} MB</span>
                </div>
                <button class="btn ${installed ? 'btn-secondary' : 'btn-primary'} btn-sm ws-install-btn" data-ws-id="${esc(item.id)}" ${busy ? 'disabled' : ''}>
                  ${busy ? esc(t('ws_installing')) : installed ? esc(t('ws_installed')) : esc(t('ws_install'))}
                </button>
              </div>
            </div>
          </article>
        `;
      })
      .join('');

    grid.querySelectorAll('.ws-install-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const wsId = btn.getAttribute('data-ws-id');
        const entry = (state.workshopCatalog?.items || []).find((i) => i.id === wsId);
        if (!entry) return;

        // If already installed, apply immediately!
        if (state.wallpapers.some((w) => w.id === entry.id)) {
          await applyWallpaperById(entry.id);
          return;
        }

        state.installingWsIds.add(wsId);
        renderWorkshopGrid();
        try {
          const installedItem = await invoke('install_workshop_item', entry);
          const snap = await invoke('get_snapshot');
          applySnapshot(snap);
          state.selectedId = installedItem.id;
          showToast(`Installed "${installedItem.name}"`, 'success');
          renderAll();
        } catch (err) {
          showToast(err.message, 'error');
        } finally {
          state.installingWsIds.delete(wsId);
          renderWorkshopGrid();
        }
      });
    });
  }

  // =========================================================================
  // Creator Studio (Live Video Preview + Frame Capture + Live WebGL Shader)
  // =========================================================================
  let shaderAnimId = null;

  function switchCreatorType(type) {
    state.creator.type = type;
    state.creator.thumbnailDataUrl = null;
    document.getElementById('creator-thumb-status').textContent = t('thumb_auto');

    document.querySelectorAll('#creator-type-tabs .seg-btn').forEach((b) => {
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
      if (!codeEl.value.includes('mainImage')) codeEl.value = DEFAULT_SHADER_TEMPLATE;
      renderCreatorShaderPreview();
    } else {
      fileSec.classList.remove('hidden');
      codeSec.classList.remove('hidden');
      if (codeEl.value.includes('mainImage') || !codeEl.value.trim()) codeEl.value = DEFAULT_HTML_TEMPLATE;
      renderCreatorHtmlPreview();
    }
  }

  function renderCreatorVideoPreview() {
    stopCreatorShader();
    const stage = document.getElementById('creator-stage');
    if (!state.creator.previewUrl) {
      stage.innerHTML = `<div class="stage-placeholder">${esc(t('stage_placeholder'))}</div>`;
      return;
    }
    const isGif = (state.creator.fileName || '').toLowerCase().endsWith('.gif');
    if (isGif) {
      stage.innerHTML = `<img id="creator-media-el" src="${esc(state.creator.previewUrl)}" alt="Preview" />`;
    } else {
      stage.innerHTML = `<video id="creator-media-el" src="${esc(state.creator.previewUrl)}" autoplay loop muted playsinline crossorigin="anonymous"></video>`;
    }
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

    const compile = (type, src) => {
      const s = gl.createShader(type);
      gl.shaderSource(s, src);
      gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) return null;
      return s;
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
    const code = document.getElementById('creator-code').value;
    const iframe = document.createElement('iframe');
    iframe.setAttribute('sandbox', 'allow-scripts');
    iframe.srcdoc = code;
    stage.innerHTML = '';
    stage.appendChild(iframe);
  }

  function captureCreatorThumbnail() {
    const out = document.createElement('canvas');
    out.width = 640;
    out.height = 360;
    const ctx = out.getContext('2d');

    const videoEl = document.querySelector('#creator-stage video');
    const glCanvas = document.getElementById('creator-gl-canvas');

    if (videoEl && videoEl.readyState >= 2) {
      ctx.drawImage(videoEl, 0, 0, out.width, out.height);
      state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.86);
      document.getElementById('creator-thumb-status').textContent = t('thumb_captured');
      showToast(t('thumb_captured'), 'success');
      return;
    }

    if (glCanvas) {
      ctx.drawImage(glCanvas, 0, 0, out.width, out.height);
      state.creator.thumbnailDataUrl = out.toDataURL('image/jpeg', 0.88);
      document.getElementById('creator-thumb-status').textContent = t('thumb_captured');
      showToast(t('thumb_captured'), 'success');
      return;
    }

    showToast('Load a video or shader first to capture a thumbnail', 'error');
  }

  // =========================================================================
  // Displays View
  // =========================================================================
  function renderDisplays() {
    const stage = document.getElementById('monitor-stage');
    const list = document.getElementById('monitor-list');
    const activeTarget = state.playback?.monitor_target || 'primary';

    stage.innerHTML = state.monitors
      .map((m) => {
        const selected =
          activeTarget === 'all' ||
          activeTarget === String(m.id) ||
          (activeTarget === 'primary' && m.is_primary);
        return `
          <button class="monitor-box ${selected ? 'active' : ''}" data-mon="${m.id}">
            <span class="monitor-num">${m.id + 1}</span>
            <span>${esc(m.name)}</span>
            <span class="monitor-res">${m.width} × ${m.height}</span>
          </button>
        `;
      })
      .join('');

    list.innerHTML = state.monitors
      .map((m) => {
        const selected =
          activeTarget === String(m.id) || (activeTarget === 'primary' && m.is_primary);
        return `
          <div class="monitor-card">
            <div>
              <div class="setting-name">${esc(m.name)}</div>
              <div class="setting-desc">${m.width}×${m.height} · Offset (${m.x}, ${m.y})</div>
            </div>
            <button class="btn ${selected ? 'btn-primary' : 'btn-secondary'} btn-sm mon-select-btn" data-mon="${m.id}">
              ${selected ? 'Active' : 'Use'}
            </button>
          </div>
        `;
      })
      .join('');

    const bindSelect = (el) => {
      el.addEventListener('click', async () => {
        const mon = el.getAttribute('data-mon');
        try {
          state.playback = await invoke('update_playback', { monitor_target: mon });
          renderDisplays();
          renderInspector();
          showToast(`Display target updated`, 'success');
        } catch (err) {
          showToast(err.message, 'error');
        }
      });
    };
    stage.querySelectorAll('.monitor-box').forEach(bindSelect);
    list.querySelectorAll('.mon-select-btn').forEach(bindSelect);
  }

  // =========================================================================
  // Settings View
  // =========================================================================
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
  }

  async function saveCurrentSettings() {
    if (!state.settings) return;
    const next = {
      ...state.settings,
      auto_pause_fullscreen: document.getElementById('set-auto-fs').checked,
      auto_pause_battery: document.getElementById('set-auto-bat').checked,
      mute_on_focus_loss: document.getElementById('set-mute-fs').checked,
      interactive_mouse: document.getElementById('set-mouse').checked,
      start_with_windows: document.getElementById('set-autostart').checked,
      minimize_to_tray: document.getElementById('set-tray').checked,
      language: document.getElementById('set-language').value,
      workshop_registry_url: document.getElementById('set-registry-url').value.trim(),
    };
    try {
      state.settings = await invoke('update_settings', next);
      applyTranslations();
      renderAll();
      showToast('Settings saved', 'success');
    } catch (e) {
      showToast(e.message, 'error');
    }
  }

  // =========================================================================
  // UI Event Bindings
  // =========================================================================
  function bindUIEvents() {
    // Sidebar navigation
    document.querySelectorAll('.nav-item').forEach((btn) => {
      btn.addEventListener('click', () => switchView(btn.getAttribute('data-view')));
    });

    // Global keyboard shortcuts
    window.addEventListener('keydown', (e) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault();
        if (state.view === 'workshop') document.getElementById('workshop-search').focus();
        else {
          switchView('library');
          document.getElementById('library-search').focus();
        }
      } else if (e.key === 'Escape') {
        closeUrlModal();
      }
    });

    // Quick Language Toggle in dock
    document.getElementById('btn-quick-lang').addEventListener('click', async () => {
      if (!state.settings) return;
      const nextLang = state.settings.language === 'ru' ? 'en' : 'ru';
      document.getElementById('set-language').value = nextLang;
      await saveCurrentSettings();
    });

    // Dock controls
    document.getElementById('dock-btn-pause').addEventListener('click', async () => {
      if (!state.playback) return;
      state.playback = await invoke('update_playback', {
        paused_manual: !state.playback.paused_manual,
      });
      renderEngineDock();
    });

    document.getElementById('dock-btn-mute').addEventListener('click', async () => {
      if (!state.playback) return;
      const nextMuted = !state.playback.muted;
      const vol = !nextMuted && state.playback.volume < 0.05 ? 0.5 : state.playback.volume;
      state.playback = await invoke('update_playback', { muted: nextMuted, volume: vol });
      renderEngineDock();
      syncInspectorControls();
    });

    document.getElementById('dock-btn-stop').addEventListener('click', async () => {
      state.playback = await invoke('stop_wallpaper');
      renderEngineDock();
      renderLibraryGrid();
      renderInspector();
    });

    // Library filters & search
    document.querySelectorAll('#library-type-filter .seg-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('#library-type-filter .seg-btn').forEach((b) => b.classList.remove('active'));
        btn.classList.add('active');
        state.libraryFilter = btn.getAttribute('data-filter');
        renderLibraryGrid();
      });
    });

    document.getElementById('library-search').addEventListener('input', (e) => {
      state.libraryQuery = e.target.value;
      renderLibraryGrid();
    });

    // Import button
    document.getElementById('btn-import-file').addEventListener('click', async () => {
      try {
        const res = await invoke('pick_import_file');
        if (res && res.cancelled) return;
        const snap = await invoke('get_snapshot');
        applySnapshot(snap);
        state.selectedId = res.id;
        renderAll();
        showToast(`Imported "${res.name}"`, 'success');
      } catch (e) {
        showToast(e.message, 'error');
      }
    });

    // Inspector controls
    document.getElementById('insp-btn-apply').addEventListener('click', () => {
      if (state.selectedId) applyWallpaperById(state.selectedId);
    });

    document.getElementById('insp-monitor-select').addEventListener('change', async (e) => {
      state.playback = await invoke('update_playback', { monitor_target: e.target.value });
      renderDisplays();
    });

    document.getElementById('insp-speed').addEventListener('input', async (e) => {
      const val = parseFloat(e.target.value);
      document.getElementById('insp-speed-val').textContent = `${val.toFixed(2)}x`;
      state.playback = await invoke('update_playback', { speed: val });
    });

    document.getElementById('insp-volume').addEventListener('input', async (e) => {
      const pct = parseInt(e.target.value, 10);
      document.getElementById('insp-vol-val').textContent = `${pct}%`;
      state.playback = await invoke('update_playback', {
        volume: pct / 100,
        muted: pct === 0,
      });
      renderEngineDock();
    });

    document.querySelectorAll('#insp-fit-group .seg-btn').forEach((btn) => {
      btn.addEventListener('click', async () => {
        const fit = btn.getAttribute('data-fit');
        state.playback = await invoke('update_playback', { fit_mode: fit });
        syncInspectorControls();
      });
    });

    document.getElementById('insp-btn-export').addEventListener('click', async () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      if (!wp) return;
      try {
        const res = await invoke('export_wallpaper', { wallpaper_id: wp.id, name: wp.name });
        if (res && res.cancelled) return;
        showToast(`Exported .aether → ${res.path}`, 'success');
      } catch (e) {
        showToast(e.message, 'error');
      }
    });

    document.getElementById('insp-btn-share').addEventListener('click', async () => {
      const wp = state.wallpapers.find((w) => w.id === state.selectedId);
      if (!wp) return;
      await invoke('open_github_submission', {
        name: wp.name,
        author: wp.author,
        type: wp.type,
        tags: wp.tags || [],
        description: wp.description || '',
      });
      showToast('Opened GitHub Workshop submission', 'success');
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
        showToast(`Deleted "${wp.name}"`, 'success');
      } catch (e) {
        showToast(e.message, 'error');
      }
    });

    // Workshop events
    document.getElementById('workshop-search').addEventListener('input', (e) => {
      state.workshopQuery = e.target.value;
      renderWorkshopGrid();
    });

    document.querySelectorAll('#workshop-tag-bar .tag-pill').forEach((pill) => {
      pill.addEventListener('click', () => {
        document.querySelectorAll('#workshop-tag-bar .tag-pill').forEach((p) => p.classList.remove('active'));
        pill.classList.add('active');
        state.workshopTag = pill.getAttribute('data-tag');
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
        showToast(`Installed "${item.name}"`, 'success');
      } catch (err) {
        showToast(err.message, 'error');
      } finally {
        btn.disabled = false;
      }
    });

    // Creator Studio events
    document.querySelectorAll('#creator-type-tabs .seg-btn').forEach((btn) => {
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

    let codeDebounce = null;
    document.getElementById('creator-code').addEventListener('input', () => {
      clearTimeout(codeDebounce);
      codeDebounce = setTimeout(() => {
        if (state.creator.type === 'shader') renderCreatorShaderPreview();
        else if (state.creator.type === 'html') renderCreatorHtmlPreview();
      }, 280);
    });

    document.getElementById('btn-capture-thumb').addEventListener('click', captureCreatorThumbnail);

    document.getElementById('btn-creator-build').addEventListener('click', async () => {
      const btn = document.getElementById('btn-creator-build');
      // Auto-capture thumbnail if user didn't click capture manually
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

      const payload = {
        name: document.getElementById('creator-name').value.trim(),
        author: document.getElementById('creator-author').value.trim() || 'Fame Github',
        description: document.getElementById('creator-desc').value.trim(),
        type: state.creator.type,
        tags: document
          .getElementById('creator-tags')
          .value.split(',')
          .map((s) => s.trim())
          .filter(Boolean),
        source_file_path: state.creator.filePath,
        shader_code: state.creator.type === 'shader' ? document.getElementById('creator-code').value : null,
        html_code: state.creator.type === 'html' ? document.getElementById('creator-code').value : null,
        thumbnail_data_url: state.creator.thumbnailDataUrl,
        resolution: document.getElementById('creator-res').value.trim() || '1920x1080',
        fps: parseInt(document.getElementById('creator-fps').value, 10) || 60,
        export_package: document.getElementById('creator-export-pkg').checked,
      };

      btn.disabled = true;
      try {
        const res = await invoke('create_wallpaper', payload);
        const snap = await invoke('get_snapshot');
        applySnapshot(snap);
        state.selectedId = res.wallpaper.id;
        renderAll();
        switchView('library');
        const suffix = res.exported_path ? ' (+ .aether exported)' : '';
        showToast(`Created "${res.wallpaper.name}"${suffix}`, 'success');
      } catch (e) {
        showToast(e.message, 'error');
      } finally {
        btn.disabled = false;
      }
    });

    document.getElementById('btn-creator-publish-gh').addEventListener('click', () => {
      invoke('open_github_submission', {
        name: document.getElementById('creator-name').value.trim() || 'My Live Wallpaper',
        author: document.getElementById('creator-author').value.trim() || 'Fame Github',
        type: state.creator.type,
        tags: document
          .getElementById('creator-tags')
          .value.split(',')
          .map((s) => s.trim())
          .filter(Boolean),
        description: document.getElementById('creator-desc').value.trim(),
      });
    });

    document.getElementById('btn-creator-open-exports').addEventListener('click', () => {
      invoke('open_folder', { kind: 'exports' });
    });

    // Displays
    document.getElementById('btn-span-all').addEventListener('click', async () => {
      state.playback = await invoke('update_playback', { monitor_target: 'all' });
      renderDisplays();
      renderInspector();
      showToast('Spanning wallpaper across all displays', 'success');
    });

    // Settings
    ['set-auto-fs', 'set-auto-bat', 'set-mute-fs', 'set-mouse', 'set-autostart', 'set-tray', 'set-language'].forEach(
      (id) => {
        document.getElementById(id).addEventListener('change', saveCurrentSettings);
      }
    );
    document.getElementById('btn-save-registry').addEventListener('click', async () => {
      await saveCurrentSettings();
      loadWorkshop();
    });
    document.getElementById('btn-open-wp-folder').addEventListener('click', () => {
      invoke('open_folder', {});
    });
  }

  function switchView(viewName) {
    state.view = viewName;
    document.querySelectorAll('.nav-item').forEach((b) => {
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
    const m = document.getElementById('modal-url');
    m.classList.remove('hidden');
    const inp = document.getElementById('modal-url-input');
    inp.value = '';
    setTimeout(() => inp.focus(), 20);
  }

  function closeUrlModal() {
    document.getElementById('modal-url').classList.add('hidden');
  }

  function showToast(message, type = 'info') {
    const stack = document.getElementById('toast-stack');
    const el = document.createElement('div');
    el.className = `toast ${type}`;
    el.textContent = message;
    stack.appendChild(el);
    setTimeout(() => {
      el.style.opacity = '0';
      el.style.transition = 'opacity 180ms ease';
      setTimeout(() => el.remove(), 200);
    }, 3200);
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
