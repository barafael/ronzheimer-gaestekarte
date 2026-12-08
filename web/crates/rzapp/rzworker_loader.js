// Starts the corpus worker (crates/rzworker), which Trunk builds as a no-modules script. The query
// string (?v=<build>) is passed on so a new deploy never mixes with cached files of an older one.
self.postMessage(JSON.stringify({ type: "progress", file: "wasm", done_bytes: 0, total_bytes: 1, ms: 0 }));
importScripts("./rzworker.js" + self.location.search);
wasm_bindgen("./rzworker_bg.wasm" + self.location.search);
