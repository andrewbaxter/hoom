if (typeof importScripts === "function") {
  importScripts("compat.js", "background_wasm.js");
}

const hoomBackgroundReady = hoom_background({
  module_or_path: browser.runtime.getURL("background_wasm_bg.wasm"),
});

const hoomBackgroundCall = (/** @type {() => void} */ f) => {
  hoomBackgroundReady.then(f, (e) => {
    console.error("hoom: couldn't start the background script", e);
  });
};

browser.runtime.onMessage.addListener((req, sender, sendResponse) => {
  hoomBackgroundCall(() => {
    hoom_background.on_message(req, sender, sendResponse);
  });
  return true;
});

if (browser.webRequest) {
  browser.webRequest.onBeforeRequest.addListener(
    (details) => {
      hoomBackgroundCall(() => {
        hoom_background.on_main_frame_request(details);
      });
    },
    { urls: ["<all_urls>"], types: ["main_frame"] },
  );
} else {
  browser.webNavigation.onCommitted.addListener((details) => {
    hoomBackgroundCall(() => {
      hoom_background.on_main_frame_request(details);
    });
  });
}

browser.webNavigation.onErrorOccurred.addListener((details) => {
  hoomBackgroundCall(() => {
    hoom_background.on_navigation_error(details);
  });
});

browser.tabs.onRemoved.addListener((tabId) => {
  hoomBackgroundCall(() => {
    hoom_background.on_tab_removed(tabId);
  });
});

browser.alarms.onAlarm.addListener((alarm) => {
  hoomBackgroundCall(() => {
    hoom_background.on_alarm(alarm);
  });
});
