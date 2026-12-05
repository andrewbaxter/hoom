{
  const g = /** @type {any} */ (globalThis);
  if (g.browser == null) {
    g.browser = g.chrome;
  }
}

/** @type {Promise<Set<string>>} */
const knownOrigins = (async () => {
  try {
    const resp = await fetch(browser.runtime.getURL("known_providers.json"));
    /** @type {{origin: string}[]} */
    const table = await resp.json();
    return new Set(table.map((p) => p.origin));
  } catch (e) {
    console.error("hoom: couldn't load known providers", e);
    return new Set();
  }
})();

browser.runtime.onMessage.addListener(
  /** @type {(msg: any, sender: any) => undefined} */ (msg, sender) => {
    if (msg == null || msg.kind !== "page") {
      return;
    }
    const tabId = sender.tab?.id;
    if (tabId == null) {
      return;
    }
    knownOrigins.then((known) => {
      /** @type {string} */
      let text;
      /** @type {string} */
      let color;
      if (msg.identity) {
        text = "ID";
        color = "#2a7a2a";
      } else if (msg.login) {
        text = "IN";
        color = "#2a4a9a";
      } else if (typeof msg.origin === "string" && known.has(msg.origin)) {
        text = "ID";
        color = "#6e7078";
      } else {
        text = "";
        color = "#000000";
      }
      browser.action.setBadgeText({ tabId: tabId, text: text });
      browser.action.setBadgeBackgroundColor({ tabId: tabId, color: color });
    });
    return;
  },
);
