(() => {
  {
    const g = /** @type {any} */ (globalThis);
    if (g.browser == null) {
      g.browser = g.chrome;
    }
  }

  const META_IDENTITY = "hoom-identity";
  const META_LOGIN = "hoom-login";

  const head = document.head;
  if (head == null) {
    return;
  }

  const parseMeta = /** @type {(name: string) => any} */ (name) => {
    const el = head.querySelector(`:scope > meta[name="${name}"]`);
    if (el == null) {
      return null;
    }
    const content = el.getAttribute("content");
    if (content == null) {
      return null;
    }
    try {
      return JSON.parse(content);
    } catch (e) {
      console.warn(`hoom: invalid JSON in <meta name="${name}">`, e);
      return null;
    }
  };

  const identityIconUrl = /** @type {(identity: any) => string | null} */ (
    identity,
  ) => {
    /** @type {string | null} */
    let href = null;
    if (typeof identity.icon === "string") {
      href = identity.icon;
    } else {
      const link = head.querySelector('link[rel~="icon"]');
      if (link != null) {
        href = link.getAttribute("href");
      }
    }
    if (href == null) {
      href = "/favicon.ico";
    }
    try {
      return new URL(href, document.baseURI).href;
    } catch (e) {
      return null;
    }
  };

  const scan = /** @type {(metaNames: string[]) => any} */ (metaNames) => {
    const identity = parseMeta(META_IDENTITY);
    const login = parseMeta(META_LOGIN);
    /** @type {{[name: string]: string}} */
    const headMeta = {};
    for (const name of metaNames) {
      const el = head.querySelector(`:scope > meta[name="${CSS.escape(name)}"]`);
      const content = el?.getAttribute("content");
      if (content != null) {
        headMeta[name] = content;
      }
    }
    return {
      url: location.href,
      identity: identity,
      identity_icon: identity != null ? identityIconUrl(identity) : null,
      favicon: identityIconUrl({}),
      head_meta: headMeta,
      login: login,
    };
  };

  /** @type {string | null} */
  let lastNotified = null;
  const notify = () => {
    const page = scan([]);
    const summary = {
      kind: "page",
      origin: location.origin,
      identity: page.identity != null,
      login: page.login != null,
    };
    const key = JSON.stringify(summary);
    if (key === lastNotified) {
      return;
    }
    lastNotified = key;
    browser.runtime.sendMessage(summary).catch(() => {
    });
  };

  browser.runtime.onMessage.addListener(
    /** @type {(msg: any, sender: any, sendResponse: (r: any) => void) => boolean | undefined} */ (
      msg,
      _sender,
      sendResponse,
    ) => {
      if (msg == null) {
        return;
      }
      switch (msg.kind) {
        case "get_page": {
          sendResponse(scan(Array.isArray(msg.meta_names) ? msg.meta_names : []));
          return;
        }
        case "start_login": {
          (async () => {
            try {
              const startUrl = new URL(msg.start);
              if (startUrl.origin !== location.origin) {
                throw new Error("Start endpoint is not on the page's origin");
              }
              const g = /** @type {any} */ (globalThis);
              /** @type {typeof fetch} */
              const pageFetch =
                g.content != null && typeof g.content.fetch === "function"
                  ? g.content.fetch.bind(g.content)
                  : fetch;
              const resp = await pageFetch(startUrl.href, {
                method: "POST",
                credentials: "same-origin",
                headers: {
                  "Content-Type": "application/json",
                  Accept: "application/json",
                },
                body: JSON.stringify(msg.body),
              });
              const text = await resp.text();
              sendResponse({ ok: resp.ok, status: resp.status, body: text });
            } catch (e) {
              sendResponse({ ok: false, error: String(e) });
            }
          })();
          return true;
        }
        default: {
          return;
        }
      }
    },
  );

  notify();

  /** @type {number | null} */
  let pending = null;
  const observer = new MutationObserver(() => {
    if (pending != null) {
      return;
    }
    pending = setTimeout(() => {
      pending = null;
      notify();
    }, 200);
  });
  observer.observe(head, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["name", "content"],
  });
})();
