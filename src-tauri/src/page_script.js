// Runs in every hosted page before its own scripts. Collects notifications and badge numbers.
// Rust reads them with __ingle_take(). The page gets no way to call Rust.
(() => {
  if (window.top !== window || window.__ingle_take) return;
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
