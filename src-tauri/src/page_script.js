// Runs in every hosted page before its own scripts. Collects notifications and badge numbers.
// Rust reads them with __ingle_take(). The page gets no way to call Rust.
(() => {
  if (window.top !== window || window.__ingle_take) return;
  // Send ordinary outbound links through the same native decision as target=_blank.
  // Leave forms, redirects, SPA handlers, downloads and explicit address entry alone.
  const site = "__INGLE_SITE__";
  const belongs = (host) => host === site || host === "[" + site + "]" || host.endsWith("." + site);
  window.addEventListener("click", (event) => {
    if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const link = event.composedPath().find((el) => el instanceof HTMLAnchorElement);
    if (!link || !link.href || link.hasAttribute("download") || (link.target && link.target !== "_self")) return;
    if (!belongs(location.hostname) || belongs(link.hostname) || !/^https?:$/.test(link.protocol)) return;
    const previous = link.getAttribute("target");
    link.target = "_blank";
    setTimeout(() => {
      if (link.target !== "_blank") return;
      if (previous === null) link.removeAttribute("target");
      else link.target = previous;
    }, 0);
  });

  const box = { badge: null, notes: [] };
  const add = (title, options) => {
    if (box.notes.length < 20) {
      box.notes.push({ title: String(title), body: String((options && options.body) || "") });
    }
  };
  class Note extends EventTarget {
    constructor(title, options) {
      super();
      this.title = String(title);
      this.body = (options && options.body) || "";
      this.onclick = this.onclose = this.onerror = this.onshow = null;
      add(title, options);
    }
    close() {}
    static get permission() {
      return "granted";
    }
    static get maxActions() {
      return 0;
    }
    static requestPermission(callback) {
      if (callback) callback("granted");
      return Promise.resolve("granted");
    }
  }
  const set = (target, name, value) => {
    try {
      Object.defineProperty(target, name, { value, writable: true, configurable: true });
    } catch (_) {
      /* the page keeps its own version */
    }
  };
  set(window, "Notification", Note);
  if (window.ServiceWorkerRegistration) {
    set(ServiceWorkerRegistration.prototype, "showNotification", (title, options) => {
      add(title, options);
      return Promise.resolve();
    });
  }
  set(navigator, "setAppBadge", (count) => {
    box.badge = count === undefined ? "dot" : Number(count) || 0;
    return Promise.resolve();
  });
  set(navigator, "clearAppBadge", () => {
    box.badge = 0;
    return Promise.resolve();
  });
  Object.defineProperty(window, "__ingle_take", {
    value: () => ({ badge: box.badge, notes: box.notes.splice(0) }),
  });
})();
