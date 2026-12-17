"use strict";

/*
 * Native DWG decoding runs in a local Web Worker so a large file cannot block
 * canvas gestures or the viewer's UI thread. The original ArrayBuffer is
 * transferred to the worker; the parser and its in-memory DXF output stay local.
 */
function vwDwgRead(buffer) {
  return new Promise(function (resolve, reject) {
    var worker = new Worker("./drawing-dwg-worker.js");
    var settled = false;

    function finish(callback, value) {
      if (settled) return;
      settled = true;
      worker.terminate();
      callback(value);
    }

    worker.onmessage = function (event) {
      if (event.data && typeof event.data.text === "string") {
        finish(resolve, event.data.text);
      } else {
        finish(reject, new Error(
          event.data && event.data.error || "The DWG parser could not read this drawing."
        ));
      }
    };
    worker.onerror = function (event) {
      finish(reject, new Error(event.message || "The DWG parser worker failed."));
    };
    worker.postMessage(buffer, [buffer]);
  });
}
