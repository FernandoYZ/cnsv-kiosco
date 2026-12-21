// Hand-written progressive enhancements. Every page works without JavaScript;
// this file only adds conveniences on top of server-rendered HTML.
(function () {
  'use strict';

  const TOAST_KEY = 'kiosco:toast';
  // A page fetched on press/hover is used only if the tap follows soon after,
  // so data shown is never older than this.
  const PREFETCH_TTL_MS = 5000;
  // The progress bar only appears when a screen takes longer than this.
  const PROGRESS_DELAY_MS = 150;
  const reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');

  function showToast(text) {
    const el = document.createElement('div');
    el.setAttribute('role', 'status');
    el.className = 'fixed top-6 left-1/2 z-[100] -translate-x-1/2 rounded-2xl bg-gray-900 px-5 py-3 text-[15px] font-semibold text-white shadow-xl transition-opacity duration-300';
    el.textContent = text;
    document.body.appendChild(el);
    fadeOut(el);
  }

  function fadeOut(el) {
    setTimeout(() => { el.style.opacity = '0'; }, 1800);
    setTimeout(() => el.remove(), 2200);
  }

  const withoutOk = (url) => {
    const copy = new URL(url, location.href);
    copy.searchParams.delete('ok');
    return copy;
  };

  // CSRF token of the browser session (double-submit cookie set by the server).
  const csrfToken = () => {
    const match = document.cookie.match(/(?:^|;\s*)kiosco_csrf=([^;]+)/);
    return match ? match[1] : '';
  };

  // ---------------------------------------------------------------------------
  // In-app navigation. Links and redirects are fetched and only the <body> is
  // swapped (inside a view transition when supported), so screens change
  // without the white flash of a full page load. Pages are still rendered by
  // the server and always fetched fresh: nothing is cached beyond a few seconds
  // of prefetch. Anything unexpected falls back to a regular page load.
  //
  // Each history entry remembers the screen it was opened from (`from`), which
  // replaces `document.referrer` (it does not change on pushState), and its
  // vertical scroll, restored when going back.
  // ---------------------------------------------------------------------------

  history.scrollRestoration = 'manual';

  const state = () => (history.state && history.state.kiosco ? history.state : null);
  const setState = (patch, url) => {
    try {
      history.replaceState({ ...(state() || { kiosco: true }), ...patch }, '', url);
    } catch (_) { /* Safari throttles replaceState; losing one update is harmless */ }
  };

  if (!state()) setState({ from: document.referrer || null, scroll: 0 });

  // Stylesheets and scripts of the document head. After a deploy they change
  // (hashed URLs); then a full load picks up the new assets.
  const assetKey = (doc) => [...doc.head.querySelectorAll('link[rel="stylesheet"], script[src]')]
    .map((el) => el.getAttribute('href') || el.getAttribute('src'))
    .join(' ');
  const currentAssets = assetKey(document);

  // Scripts already executed (head and body), so a page swapped in twice does
  // not load its libraries twice.
  const loadedScripts = new Set([...document.scripts].map((s) => s.src).filter(Boolean));

  function routable(link) {
    if (!link || !link.href || link.hasAttribute('download') || link.hasAttribute('data-reload')) return false;
    if (link.target && link.target !== '_self') return false;
    const url = new URL(link.href, location.href);
    if (url.origin !== location.origin) return false;
    if (url.pathname.startsWith('/public/') || url.pathname === '/sw.js') return false;
    // In-page anchor.
    if (url.hash && url.pathname === location.pathname && url.search === location.search) return false;
    return true;
  }

  const prefetched = new Map();

  function load(url, signal) {
    return fetch(url, { credentials: 'same-origin', signal, headers: { Accept: 'text/html' } })
      .then(async (response) => ({ response, html: await response.text() }));
  }

  function prefetch(url) {
    const key = url.href;
    const hit = prefetched.get(key);
    if (hit && Date.now() - hit.at < PREFETCH_TTL_MS) return;
    const promise = load(key);
    promise.catch(() => prefetched.delete(key));
    prefetched.set(key, { promise, at: Date.now() });
  }

  function takePrefetched(url) {
    const hit = prefetched.get(url.href);
    prefetched.delete(url.href);
    return hit && Date.now() - hit.at < PREFETCH_TTL_MS ? hit.promise : null;
  }

  // Thin bar at the top, only for slow answers: instant screens stay clean.
  function startProgress() {
    let bar = null;
    const timer = setTimeout(() => {
      bar = document.createElement('div');
      bar.className = 'nav-progress';
      bar.setAttribute('aria-hidden', 'true');
      document.documentElement.appendChild(bar);
    }, PROGRESS_DELAY_MS);
    return () => {
      clearTimeout(timer);
      if (bar) bar.remove();
    };
  }

  function fullLoad(url, mode) {
    if (mode === 'replace') location.replace(url);
    else if (mode === 'pop') location.reload();
    else location.assign(url);
  }

  // Run the <script> tags of a swapped-in body (DOMParser leaves them inert).
  async function runScripts(root) {
    for (const old of root.querySelectorAll('script')) {
      if (old.src && loadedScripts.has(old.src)) continue;
      const script = document.createElement('script');
      for (const attr of old.attributes) script.setAttribute(attr.name, attr.value);
      script.textContent = old.textContent;
      let done = null;
      if (old.src) {
        loadedScripts.add(old.src);
        script.async = false;
        done = new Promise((resolve) => {
          script.onload = resolve;
          // Flaky network: try again the next time the screen is opened.
          script.onerror = () => { loadedScripts.delete(old.src); resolve(); };
        });
      }
      old.replaceWith(script);
      if (done) await done;
    }
  }

  let navigationId = 0;
  let inFlight = null;

  // mode: 'push' (new screen), 'replace' (same history entry) or 'pop'
  // (back/forward: the URL already changed). `ready` is an answer already in
  // hand, such as the redirect that followed a form submission. Resolves once
  // the new screen is shown.
  async function navigate(url, mode, ready) {
    const id = ++navigationId;
    clearTimeout(hoverTimer);
    // A pending scroll save would land on whichever entry is current later.
    clearTimeout(saveTimer);
    if (inFlight) inFlight.abort();
    const controller = new AbortController();
    inFlight = controller;
    const stopProgress = startProgress();

    let result = ready;
    let failed = false;
    try {
      if (!result) result = await (takePrefetched(url) || load(url.href, controller.signal));
    } catch (_) {
      failed = true;
    }
    stopProgress();
    if (id !== navigationId) return; // a newer tap won
    inFlight = null;
    if (failed) {
      // Offline or network error: a regular load shows the browser's (or the
      // service worker's) own page.
      fullLoad(url.href, mode);
      return;
    }

    const { response, html } = result;
    const target = new URL(response.url || url.href);
    const type = response.headers.get('content-type') || '';
    const doc = type.includes('text/html') ? new DOMParser().parseFromString(html, 'text/html') : null;
    // Expired session (redirect to /login), non-HTML answers and a new deploy
    // get a regular load.
    if (!doc || !doc.body || target.pathname === '/login' || assetKey(doc) !== currentAssets) {
      fullLoad(target.href, mode);
      return;
    }

    // A link to the screen already shown refreshes it, like a regular link
    // does: no duplicate history entry.
    if (mode === 'push' && target.href === location.href) mode = 'replace';
    const samePath = target.pathname === location.pathname;
    let scroll = samePath ? window.scrollY : 0;
    if (mode === 'push') {
      setState({ scroll: window.scrollY });
      history.pushState({ kiosco: true, from: location.href, scroll: 0 }, '', target.href);
    } else if (mode === 'replace') {
      setState({ scroll }, target.href);
    } else {
      scroll = (state() && state().scroll) || 0;
      if (target.href !== location.href) setState({}, target.href);
    }

    const swap = () => {
      // Horizontal strips (grade tabs, the weekly table) keep their position.
      const kept = new Map();
      document.querySelectorAll('[data-keep-scroll]').forEach((el) => kept.set(el.dataset.keepScroll, el.scrollLeft));
      document.title = doc.title;
      document.body.replaceWith(doc.body);
      document.querySelectorAll('[data-keep-scroll]').forEach((el) => {
        if (kept.has(el.dataset.keepScroll)) el.scrollLeft = kept.get(el.dataset.keepScroll);
      });
      window.scrollTo(0, scroll);
      initPage();
    };

    // With a view transition the swap runs a frame later: scripts of the new
    // body wait for it.
    const swapped = document.startViewTransition && !reducedMotion.matches && document.visibilityState === 'visible'
      ? document.startViewTransition(swap).updateCallbackDone
      : Promise.resolve().then(swap);
    return swapped
      .then(() => runScripts(document.body))
      .then(() => { if (id === navigationId) initReceipt(); })
      .catch((error) => console.error(error));
  }

  // Short vibration as touch feedback (Android; elsewhere it does nothing).
  const haptic = (ms = 10) => {
    try { if (navigator.vibrate) navigator.vibrate(ms); } catch (_) { /* unsupported */ }
  };

  // Switches (`<a role="switch">`) flip at once; their look follows aria-checked.
  function markSwitch(link) {
    if (link.getAttribute('role') !== 'switch') return;
    link.setAttribute('aria-checked', String(link.getAttribute('aria-checked') !== 'true'));
    haptic();
  }

  // Tabs answer at once: the tapped one turns active before the page arrives.
  function markTab(link) {
    const tabs = link.closest('[data-tabs]');
    if (!tabs) return;
    const current = tabs.querySelector('[aria-current="page"]');
    if (!current || current === link) return;
    const activeClass = current.className;
    current.className = link.className;
    link.className = activeClass;
    current.removeAttribute('aria-current');
    link.setAttribute('aria-current', 'page');
  }

  document.addEventListener('click', (event) => {
    if (event.defaultPrevented || event.button !== 0 || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    const link = event.target.closest('a[href]');
    if (!routable(link)) return;
    event.preventDefault();
    markTab(link);
    markSwitch(link);
    // Links with data-replace swap the current history entry (e.g. "Editar"),
    // so going back does not step through every intermediate state.
    navigate(new URL(link.href, location.href), link.hasAttribute('data-replace') ? 'replace' : 'push');
  });

  // Start fetching as soon as the finger touches a link (~100-200 ms before
  // the click), or when the mouse rests on it.
  document.addEventListener('pointerdown', (event) => {
    if (event.button !== 0) return;
    clearTimeout(hoverTimer);
    const link = event.target.closest('a[href]');
    if (routable(link)) prefetch(new URL(link.href, location.href));
  }, { passive: true });

  // Real mouse only: touch screens also fire emulated hover events after a tap.
  let hoverTimer = null;
  document.addEventListener('pointerover', (event) => {
    if (event.pointerType !== 'mouse') return;
    const link = event.target.closest('a[href]');
    // After a swap the cursor rests on the new screen's link to itself.
    if (!routable(link) || link.href === location.href) return;
    clearTimeout(hoverTimer);
    hoverTimer = setTimeout(() => prefetch(new URL(link.href, location.href)), 80);
  });
  document.addEventListener('pointerout', () => clearTimeout(hoverTimer));

  // iOS only applies :active styles when the page listens to touches.
  document.addEventListener('touchstart', () => {}, { passive: true });

  // Pull to refresh. Chrome's own gesture is turned off in app.css because it
  // reloads the whole page (white flash); this one refreshes the screen in place.
  const PULL_START_PX = 10; // ignore tiny moves at the top
  const PULL_RESISTANCE = 0.5; // the indicator moves half as much as the finger
  const PULL_THRESHOLD_PX = 70; // indicator distance that triggers the refresh
  const PULL_MAX_PX = 110;
  const PULL_ICON = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8"/><path d="M21 3v5h-5"/></svg>';
  let pull = null;
  let refreshing = false;

  document.addEventListener('touchstart', (event) => {
    if (refreshing || event.touches.length !== 1 || window.scrollY > 0) return;
    const touch = event.touches[0];
    pull = { x: touch.clientX, y: touch.clientY, el: null, ready: false };
  }, { passive: true });

  document.addEventListener('touchmove', (event) => {
    if (!pull) return;
    const touch = event.touches[0];
    const dx = touch.clientX - pull.x;
    const dy = touch.clientY - pull.y;
    if (!pull.el) {
      // Horizontal swipes (tab strips, the weekly table) and upward scrolls
      // are not pulls.
      if (dy < -PULL_START_PX || Math.abs(dx) > Math.abs(dy) + PULL_START_PX || window.scrollY > 0) {
        pull = null;
        return;
      }
      if (dy < PULL_START_PX) return;
      pull.el = document.createElement('div');
      pull.el.className = 'ptr';
      pull.el.setAttribute('aria-hidden', 'true');
      pull.el.innerHTML = PULL_ICON;
      document.documentElement.appendChild(pull.el);
    }
    const distance = Math.min(Math.max(0, dy - PULL_START_PX) * PULL_RESISTANCE, PULL_MAX_PX);
    const ready = distance >= PULL_THRESHOLD_PX;
    if (ready && !pull.ready) haptic();
    pull.ready = ready;
    pull.el.classList.toggle('ptr-ready', ready);
    pull.el.style.transform = `translateY(${distance}px) rotate(${distance * 3}deg)`;
    pull.el.style.opacity = String(Math.min(1, distance / PULL_THRESHOLD_PX));
  }, { passive: true });

  const endPull = async (event) => {
    const current = pull;
    pull = null;
    if (!current || !current.el) return;
    if (!current.ready || event.type === 'touchcancel') {
      current.el.remove();
      return;
    }
    refreshing = true;
    current.el.style.transform = `translateY(${PULL_THRESHOLD_PX}px)`;
    current.el.style.opacity = '1';
    current.el.classList.add('ptr-loading');
    prefetched.delete(location.href); // always fresh data
    try {
      await navigate(new URL(location.href), 'replace');
    } finally {
      current.el.remove();
      refreshing = false;
    }
  };
  document.addEventListener('touchend', endPull, { passive: true });
  document.addEventListener('touchcancel', endPull, { passive: true });

  window.addEventListener('popstate', () => {
    if (!state()) {
      location.reload();
      return;
    }
    navigate(new URL(location.href), 'pop');
  });

  // Some browsers (Safari) restore pages from the back-forward cache even with
  // `Cache-Control: no-store`; reload so data is never stale after going back.
  window.addEventListener('pageshow', (event) => {
    if (event.persisted) location.reload();
  });

  // POST forms: confirm if asked, block double submits and keep the history
  // like a native app. The server answers with a redirect (PRG); instead of
  // pushing a new entry we either replace the current one (same screen) or go
  // back when the destination is the screen we came from.
  document.addEventListener('submit', async (event) => {
    const form = event.target;
    const message = form.dataset.confirm;
    if (message && !confirm(message)) {
      event.preventDefault();
      return;
    }
    if (form.method.toLowerCase() !== 'post') return;

    event.preventDefault();
    if (form.dataset.sent) return;
    form.dataset.sent = '1';
    // Data changes now: pages fetched before the submit are outdated.
    prefetched.clear();
    const body = new URLSearchParams(new FormData(form));
    form.querySelectorAll('button[type="submit"]').forEach((button) => {
      button.disabled = true;
      button.classList.add('opacity-60');
      button.setAttribute('aria-busy', 'true'); // spinner (app.css)
    });

    let response;
    try {
      response = await fetch(form.action, {
        method: 'POST',
        body,
        credentials: 'same-origin',
        headers: { 'X-CSRF-Token': csrfToken() },
      });
    } catch (_) {
      // Network failure: fall back to a regular submission.
      delete form.dataset.sent;
      if (!form.elements.csrf_token) {
        const field = document.createElement('input');
        field.type = 'hidden';
        field.name = 'csrf_token';
        field.value = csrfToken();
        form.append(field);
      }
      form.submit();
      return;
    }

    const html = await response.text();
    if (!response.ok || !response.redirected) {
      // Error page (or unexpected answer): show it in place.
      document.open();
      document.write(html);
      document.close();
      return;
    }

    const target = new URL(response.url);
    haptic(15); // saved
    const here = withoutOk(location.href);
    const from = state() && state().from;
    const previous = from ? withoutOk(from) : null;
    // Leaving the session never goes back: after login the /login entry was
    // replaced, so the previous history entry may be outside the app.
    const leavingSession = target.pathname === '/login';

    if (leavingSession) {
      location.replace(target.href);
    } else if (target.pathname !== here.pathname && previous
        && previous.origin === here.origin && previous.pathname === target.pathname) {
      const text = new DOMParser().parseFromString(html, 'text/html').querySelector('[data-toast]');
      try { if (text) sessionStorage.setItem(TOAST_KEY, text.textContent.trim()); } catch (_) { /* ignore */ }
      history.back();
    } else {
      // The redirect's page is already here: show it without another request.
      navigate(target, 'replace', { response, html });
    }
  });

  // <button data-back> goes back in history.
  document.addEventListener('click', (event) => {
    if (event.target.closest('[data-back]')) history.back();
  });

  // <select data-navigate>: option values are URLs.
  document.addEventListener('change', (event) => {
    const select = event.target.closest('select[data-navigate]');
    if (select) navigate(new URL(select.value, location.href), 'push');
  });

  // Bottom navigation hides while scrolling down. The scroll position is also
  // saved in the history entry, to restore it when coming back.
  let lastY = 0;
  let ticking = false;
  let saveTimer = null;
  window.addEventListener('scroll', () => {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => setState({ scroll: window.scrollY }), 250);
    if (ticking) return;
    ticking = true;
    requestAnimationFrame(() => {
      const bottomNav = document.getElementById('bottom-nav');
      const current = window.scrollY;
      if (bottomNav) {
        if (current > lastY && current > 50) bottomNav.style.transform = 'translateY(calc(100% + 40px))';
        else if (current < lastY) bottomNav.style.transform = '';
      }
      lastY = Math.max(current, 0);
      ticking = false;
    });
  }, { passive: true });

  // <button data-share-text="...">: share a text message (WhatsApp, SMS…).
  // Falls back to WhatsApp Web where the Web Share API is not available.
  document.addEventListener('click', async (event) => {
    const button = event.target.closest('button[data-share-text]');
    if (!button) return;
    const text = button.dataset.shareText;
    if (navigator.share) {
      try { await navigator.share({ text }); } catch (_) { /* cancelled */ }
    } else {
      window.open('https://wa.me/?text=' + encodeURIComponent(text), '_blank', 'noopener');
    }
  });

  // ---------------------------------------------------------------------------
  // Per-screen setup: runs on the first load and after every swapped screen.
  // Listeners attached here belong to elements of the current <body>, so they
  // go away with it.
  // ---------------------------------------------------------------------------

  function initPage() {
    lastY = window.scrollY;

    // Toast rendered by the server (`?ok=`): fade out and drop the parameter so
    // a reload does not show it again.
    const toast = document.querySelector('[data-toast]');
    if (toast) {
      fadeOut(toast);
      const url = new URL(location.href);
      if (url.searchParams.has('ok')) {
        url.searchParams.delete('ok');
        setState({}, url);
      }
    }

    // Toast carried over after going back in history (see form submission).
    try {
      const pending = sessionStorage.getItem(TOAST_KEY);
      if (pending) {
        sessionStorage.removeItem(TOAST_KEY);
        showToast(pending);
      }
    } catch (_) { /* storage unavailable */ }

    // The active tab is always visible, also when it is far along the strip.
    document.querySelectorAll('[data-tabs]').forEach((tabs) => {
      const current = tabs.querySelector('[aria-current="page"]');
      if (!current) return;
      const start = current.offsetLeft - tabs.offsetLeft;
      const end = start + current.offsetWidth;
      if (start < tabs.scrollLeft || end > tabs.scrollLeft + tabs.clientWidth) {
        tabs.scrollLeft = start - (tabs.clientWidth - current.offsetWidth) / 2;
      }
    });

    initStudentFilter();
    initEditor();
    initNotifications();
  }

  // Push reminder card (Registro): turn the 18:00 reminder on or off for this
  // device. Hidden where the browser cannot do push or the user blocked it.
  const PUSH_SYNC_KEY = 'kiosco:push-sync';
  const PUSH_OFF_TEXT = 'De lunes a sábado, si aún no se registró ningún consumo.';
  const PUSH_ON_TEXT = 'Activado en este dispositivo: de lunes a sábado, si aún no se registró ningún consumo.';

  const base64UrlToBytes = (text) => {
    const base64 = (text + '='.repeat((4 - (text.length % 4)) % 4)).replace(/-/g, '+').replace(/_/g, '/');
    return Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  };

  const sameKey = (buffer, key) => {
    if (!buffer) return false;
    const a = new Uint8Array(buffer);
    const b = base64UrlToBytes(key);
    return a.length === b.length && a.every((value, i) => value === b[i]);
  };

  const postJson = async (url, data) => {
    const response = await fetch(url, {
      method: 'POST',
      credentials: 'same-origin',
      headers: { 'Content-Type': 'application/json', 'X-CSRF-Token': csrfToken() },
      body: JSON.stringify(data),
    });
    if (!response.ok) throw new Error(`${url}: ${response.status}`);
  };

  async function initNotifications() {
    const card = document.querySelector('[data-notificaciones]');
    if (!card) return;
    if (!('serviceWorker' in navigator && 'PushManager' in window && 'Notification' in window)) return;
    if (Notification.permission === 'denied') return;

    const key = card.dataset.clave;
    const status = card.querySelector('[data-notificaciones-estado]');
    const turnOn = card.querySelector('[data-notificaciones-activar]');
    const turnOff = card.querySelector('[data-notificaciones-desactivar]');
    const show = (on) => {
      status.textContent = on ? PUSH_ON_TEXT : PUSH_OFF_TEXT;
      turnOn.hidden = on;
      turnOff.hidden = !on;
      card.hidden = false;
    };
    const busy = (button, value) => {
      button.disabled = value;
      if (value) button.setAttribute('aria-busy', 'true');
      else button.removeAttribute('aria-busy');
    };

    let registration;
    let subscription;
    try {
      registration = await navigator.serviceWorker.ready;
      subscription = await registration.pushManager.getSubscription();
      // Subscribed with an older server key: it can no longer be used.
      if (subscription && !sameKey(subscription.options.applicationServerKey, key)) {
        await subscription.unsubscribe();
        subscription = null;
      }
      // Once per tab session, remind the server of this device (it may have
      // been dropped, or another user may have signed in on it).
      if (subscription && Notification.permission === 'granted') {
        let synced = false;
        try { synced = sessionStorage.getItem(PUSH_SYNC_KEY) === subscription.endpoint; } catch (_) { /* ignore */ }
        if (!synced) {
          await postJson('/notificaciones/suscripcion', subscription.toJSON());
          try { sessionStorage.setItem(PUSH_SYNC_KEY, subscription.endpoint); } catch (_) { /* ignore */ }
        }
      }
    } catch (error) {
      console.error(error);
      return;
    }
    if (!card.isConnected) return;
    show(Boolean(subscription) && Notification.permission === 'granted');

    turnOn.addEventListener('click', async () => {
      busy(turnOn, true);
      try {
        const permission = await Notification.requestPermission();
        if (permission !== 'granted') {
          if (permission === 'denied') card.hidden = true;
          return;
        }
        subscription = await registration.pushManager.subscribe({
          userVisibleOnly: true,
          applicationServerKey: base64UrlToBytes(key),
        });
        await postJson('/notificaciones/suscripcion', subscription.toJSON());
        try { sessionStorage.setItem(PUSH_SYNC_KEY, subscription.endpoint); } catch (_) { /* ignore */ }
        haptic(15);
        show(true);
        showToast('Recordatorio activado');
      } catch (error) {
        console.error(error);
        showToast('No se pudo activar el recordatorio');
      } finally {
        busy(turnOn, false);
      }
    });

    turnOff.addEventListener('click', async () => {
      busy(turnOff, true);
      try {
        const current = await registration.pushManager.getSubscription();
        if (current) {
          await postJson('/notificaciones/baja', { endpoint: current.endpoint });
          await current.unsubscribe();
        }
        try { sessionStorage.removeItem(PUSH_SYNC_KEY); } catch (_) { /* ignore */ }
        subscription = null;
        haptic();
        show(false);
        showToast('Recordatorio desactivado');
      } catch (error) {
        console.error(error);
        showToast('No se pudo desactivar el recordatorio');
      } finally {
        busy(turnOff, false);
      }
    });
  }

  // Student list: free-text search + grade pills.
  function initStudentFilter() {
    const filter = document.querySelector('[data-student-filter]');
    if (!filter) return;
    const rows = filter.querySelectorAll('[data-row]');
    const pills = filter.querySelectorAll('[data-filter-grade]');
    const search = filter.querySelector('[data-filter-search]');
    const count = filter.querySelector('[data-filter-count]');
    const empty = filter.querySelector('[data-filter-empty]');
    const normalize = (text) => text.normalize('NFD').replace(/[̀-ͯ]/g, '').toLowerCase();
    let grade = '';

    const apply = () => {
      const query = normalize(search.value.trim());
      let visible = 0;
      rows.forEach((row) => {
        const show = (!grade || row.dataset.grade === grade) && (!query || normalize(row.dataset.name).includes(query));
        row.classList.toggle('hidden', !show);
        if (show) visible++;
      });
      count.textContent = 'encontrados: ' + visible;
      empty.classList.toggle('hidden', visible > 0);
    };

    pills.forEach((pill) => pill.addEventListener('click', () => {
      grade = pill.dataset.filterGrade;
      pills.forEach((p) => p.classList.toggle('pill-active', p === pill));
      apply();
    }));
    search.addEventListener('input', apply);
    apply();
  }

  // Consumption editor: +/- steppers and live total.
  function initEditor() {
    const editor = document.querySelector('[data-consumo-editor]');
    if (!editor) return;
    const total = editor.querySelector('[data-total]');
    const items = [...editor.querySelectorAll('[data-product]')];

    const render = () => {
      let sum = 0;
      items.forEach((item) => {
        const input = item.querySelector('[data-qty]');
        const qty = Math.min(Number(input.max) || 999, Math.max(0, parseInt(input.value, 10) || 0));
        sum += qty * Number(item.dataset.price);
        input.classList.toggle('text-gray-400', qty === 0);
        item.querySelector('[data-step="-1"]').classList.toggle('opacity-20', qty === 0);
      });
      // Same format as the server: `1,234.50`.
      total.textContent = sum.toLocaleString('en-US', { minimumFractionDigits: 2, maximumFractionDigits: 2 });
    };

    editor.addEventListener('click', (event) => {
      const button = event.target.closest('[data-step]');
      if (!button) return;
      const input = button.closest('[data-product]').querySelector('[data-qty]');
      const next = (parseInt(input.value, 10) || 0) + Number(button.dataset.step);
      input.value = Math.min(Number(input.max) || 999, Math.max(0, next));
      haptic();
      render();
    });
    editor.addEventListener('input', render);
    render();
  }

  // Weekly receipt as a PNG, rendered with html-to-image (same library as the
  // Go app): the browser renders the node, so Tailwind v4 `oklch()` colors work.
  // The image is prepared as soon as the page is ready, because browsers only
  // allow sharing/copying right after the tap; rendering after the tap could
  // let that permission expire. Runs once html-to-image is loaded.
  function initReceipt() {
    const receipt = document.getElementById('comprobante');
    if (!receipt) return;
    let receiptPromise = null;
    const renderReceipt = () => htmlToImage.toBlob(receipt, { pixelRatio: 2, backgroundColor: '#ffffff' });
    const getReceipt = () => {
      if (!receiptPromise) {
        receiptPromise = (async () => {
          if (typeof htmlToImage === 'undefined') throw new Error('html-to-image is not loaded');
          await document.fonts.ready;
          // Safari can miss web fonts on the first pass; the second render is reliable.
          await renderReceipt();
          return renderReceipt();
        })();
        receiptPromise.catch(() => { receiptPromise = null; });
      }
      return receiptPromise;
    };
    getReceipt().catch((error) => console.error(error));

    // Share the receipt image directly (mobile share sheet → WhatsApp, etc.).
    const shareButton = document.querySelector('[data-share-receipt]');
    if (shareButton) {
      const probe = new File([''], 'probe.png', { type: 'image/png' });
      if (navigator.canShare && navigator.canShare({ files: [probe] })) {
        shareButton.hidden = false;
        const label = shareButton.querySelector('span');
        shareButton.addEventListener('click', async () => {
          try {
            const file = new File([await getReceipt()], shareButton.dataset.fileName, { type: 'image/png' });
            await navigator.share({ files: [file], text: shareButton.dataset.caption });
          } catch (error) {
            if (error.name === 'AbortError') return; // user closed the share sheet
            console.error(error);
            label.textContent = '✗ Reintenta';
            setTimeout(() => { label.textContent = 'Compartir'; }, 2000);
          }
        });
      }
    }

    // Copy as PNG (download when clipboard images are unsupported).
    const copyButton = document.querySelector('[data-copy-receipt]');
    if (copyButton) {
      const label = copyButton.querySelector('span');
      const setButton = (text, busy) => { label.textContent = text; copyButton.disabled = busy; };

      copyButton.addEventListener('click', async () => {
        setButton('Generando…', true);
        try {
          if (navigator.clipboard && window.ClipboardItem) {
            // Passing the promise keeps the tap's permission (required by Safari).
            await navigator.clipboard.write([new ClipboardItem({ 'image/png': getReceipt() })]);
            setButton('✓ Copiado', true);
          } else {
            const blob = await getReceipt();
            const link = document.createElement('a');
            link.href = URL.createObjectURL(blob);
            link.download = copyButton.dataset.fileName || 'nota-venta.png';
            link.click();
            setTimeout(() => URL.revokeObjectURL(link.href), 1000);
            setButton('✓ Descargado', true);
          }
        } catch (error) {
          console.error(error);
          setButton('✗ Error', true);
        }
        setTimeout(() => setButton('Copiar', false), 2000);
      });
    }
  }

  initPage();
  window.scrollTo(0, (state() && state().scroll) || 0);
  // First load: html-to-image is a deferred script that runs before `load`.
  if (document.readyState === 'complete') initReceipt();
  else window.addEventListener('load', initReceipt, { once: true });

  // Service worker: lets Chrome and Samsung Internet install the app (not a shortcut).
  if ('serviceWorker' in navigator) {
    navigator.serviceWorker.register('/sw.js').catch((error) => console.error(error));
  }
})();
