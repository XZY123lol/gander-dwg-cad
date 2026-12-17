"use strict";

/*
 * Native DWG decoding is done locally by the bundled WebAssembly module.
 * acadrust reads the original DWG bytes in memory; the resulting DXF text is
 * also kept in memory and passed to the existing drawing reader. No file is
 * uploaded or written to shared storage.
 */
var vwDwgModule = null;

function vwDwgRead(buffer) {
  if (!vwDwgModule) {
    vwDwgModule = import("./dwg/gander_dwg.js").then(function (module) {
      return module.default().then(function () { return module; });
    });
  }
  return vwDwgModule.then(function (module) {
    return module.dwg_to_dxf(new Uint8Array(buffer));
  });
}
