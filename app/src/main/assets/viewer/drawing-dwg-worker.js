"use strict";

var vwDwgModule = import("./gander_dwg.js").then(function (module) {
  return module.default().then(function () { return module; });
});

self.onmessage = function (event) {
  var bytes = event.data;
  if (!bytes || typeof bytes.byteLength !== "number") {
    self.postMessage({ error: "The DWG data could not be read." });
    return;
  }
  if (bytes.byteLength > 64 * 1024 * 1024) {
    self.postMessage({ error: "This DWG file is larger than Gander's 64 MiB safety limit." });
    return;
  }
  vwDwgModule.then(function (module) {
    var text = module.dwg_to_dxf(new Uint8Array(bytes));
    self.postMessage({ text: text });
  }).catch(function (error) {
    self.postMessage({ error: String(error && error.message || error) });
  });
};
