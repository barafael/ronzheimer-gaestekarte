// Starts the corpus worker (crates/rzworker), which Trunk builds as a no-modules script. The query
// string (?v=<build>) is passed on so a new deploy never mixes with cached files of an older one.
importScripts("./rzworker.js" + self.location.search);
wasm_bindgen("./rzworker_bg.wasm" + self.location.search);
