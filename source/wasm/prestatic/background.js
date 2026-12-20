if (typeof importScripts === "function") {
  importScripts("compat.js", "background_wasm.js");
}

const hoomBackgroundReady = hoom_background({
  module_or_path: browser.runtime.getURL("background_wasm_bg.wasm"),
});

browser.runtime.onMessage.addListener((req, sender, sendResponse) => {
  hoomBackgroundReady.then(
    () => {
      hoom_background.on_message(req, sender, sendResponse);
    },
    (e) => {
      console.error("hoom: couldn't start the background script", e);
    },
  );
  return true;
});
