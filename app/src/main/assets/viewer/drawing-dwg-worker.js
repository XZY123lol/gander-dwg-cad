"use strict";

var vwDwgModule = import("./gander_dwg.js").then(function (module) {
  return module.default().then(function () { return module; });
});

self.onmessage = function (event) {
  vwDwgModule.then(function (module) {
    var text = module.dwg_to_dxf(new Uint8Array(event.data));
    self.postMessage({ text: text });
  }).catch(function (error) {
    self.postMessage({ error: String(error && error.message || error) });
  });
};
