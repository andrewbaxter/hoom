hoom_content({
  module_or_path: Uint8Array.from(atob(hoomContentWasmBase64), (c) => c.charCodeAt(0)),
}).catch((e) => {
  console.error("hoom: couldn't start the content script", e);
});
