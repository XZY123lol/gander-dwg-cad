# Native DWG reader design

Status: investigation / implementation proposal. This document does not claim that DWG files are supported yet.

## Goal

Open native binary `.dwg` files directly in Gander, fully offline, without asking the user to convert them to DXF and without writing an intermediate converted file.

Keep the existing DXF reader and Canvas renderer working. Reuse the drawing page's interaction model (fit-to-extents, pan, pinch zoom and double-tap zoom).

## Repository constraints found

- The app is MIT-licensed.
- The Android app currently has no native C/C++ code and no NDK build.
- The viewer is a local, sandboxed WebView page. Its drawing page loads `drawing-dxf.js` and `drawing.js`.
- The existing DXF reader produces a renderer-oriented sketch (strokes, fills, wide polylines, text, points, extents). A DWG adapter should produce the same shape rather than fork the renderer.
- The app's privacy model is offline and permissionless. The file must continue to arrive through the existing content-URI grant; do not add broad storage or network permissions.

## Parser candidates

### Preferred candidate for a prototype: acadrust

- Upstream: https://github.com/hakanaktt/acadrust
- Crate: https://crates.io/crates/acadrust
- License: MPL-2.0 (not GPL). Keep the upstream license and notices with any bundled or modified source; review the exact crate and transitive dependency notices before release.
- The current documented release is 0.6.9. Its documentation lists native binary DWG and DXF support from R12 through R2018+ and 48 top-level entity variants. This is a format-level support statement, not a guarantee that every entity in every drawing is rendered.
- It has no-default-features mode, avoiding its optional Rayon parallelism. Its upstream CI checks the `wasm32-unknown-unknown` target.

Why this candidate: a Rust parser can be compiled to WebAssembly and called from the existing WebView, avoiding a new Android NDK/JNI toolchain and preserving the current Canvas renderer. This is a hypothesis to validate with a small build spike, not a confirmed integration.

### Not selected for the first prototype

- LibreDWG: GPL-3.0-or-later. Bundling it into this MIT project raises a licensing compatibility question that should not be silently accepted.
- libdxfrw: GPL-2.0-or-later and documented DWG version coverage is narrower.
- libopencad: MIT, but its published implementation is limited to read-only DWG R2000 (R15), with basic geometry and known omissions; upstream maintenance/build health is a concern.
- ODA Drawings SDK: broader commercial SDK with Android support, but it requires an ODA license and is not a drop-in open-source dependency.

## Proposed pipeline

1. Android receives the original DWG through the existing SAF/content-URI grant.
2. The existing viewer bridge supplies the file bytes to the drawing page. Do not turn the DWG into a DXF file on disk.
3. A small Rust/WebAssembly module uses acadrust's `DwgReader` to parse the original bytes through a seekable in-memory stream.
4. A DWG adapter maps supported document entities, layer visibility, colours, linetypes, blocks/inserts, text and extents into the same renderer-oriented sketch contract used by `drawing-dxf.js`.
5. `drawing.js` draws that sketch. DXF continues to use its current reader.

The exact WebAssembly byte-transfer and worker design must be checked against the current Android-to-WebView bridge before implementation. Prefer a worker so large drawings do not block touch input. Keep CSP local-only; no CDN, remote worker, or network fetch.

## First implementation milestone

Build a throwaway WebAssembly spike outside the production viewer and prove all of the following before routing `.dwg` to it:

- acadrust 0.6.9 builds for `wasm32-unknown-unknown` with default features disabled and only the minimum required serialization/bridge features enabled;
- a native binary DWG fixture is parsed from in-memory bytes (no filesystem path and no intermediate DXF);
- the spike can return a bounded, deterministic summary: DWG version, entity counts by type, layers, extents, and parse diagnostics;
- malformed and oversized inputs fail with a controlled error and bounded memory use;
- the resulting WASM and JS glue size are measured, including the impact on the APK;
- licence notices and the full dependency licence inventory are reviewed.

Only after that milestone passes should the production adapter be implemented.

## Rendering milestones

1. LINE, POINT, CIRCLE, ARC.
2. LWPOLYLINE, POLYLINE, ELLIPSE and SPLINE.
3. TEXT, MTEXT and text styles.
4. BLOCK and INSERT transforms, nested blocks and arrays.
5. Layer visibility, ACI/true colour, linetypes and line weights.
6. HATCH, DIMENSION and supported proxy graphics.
7. Additional 3D objects only if the 2D renderer is deliberately extended; do not silently flatten 3D solids into misleading 2D output.

Unsupported entities must be counted and reported rather than silently represented as successfully drawn.

## Security and resource limits

DWG is complex, untrusted binary input. The parser must:

- run off the UI thread (preferably in a Web Worker);
- enforce file-size, entity-count, nesting-depth and generated-point budgets;
- avoid unbounded allocations and unbounded diagnostic output;
- catch parser errors and return a user-readable failure state;
- never execute embedded scripts, macros, external references or linked resources;
- avoid loading external fonts, images, xrefs or network URLs automatically;
- be tested with truncated, malformed, fuzzed and unusually large fixtures.

## Test plan

- Unit tests for DWG-to-sketch mapping and coordinate transforms.
- Parser tests with fixtures from multiple DWG generations, including malformed files.
- Browser tests for the WebAssembly adapter and renderer contract.
- Android device test that opens a DWG through a content URI and confirms that the drawing reaches the canvas.
- Regression tests proving DXF rendering is unchanged.
- Manifest/privacy tests proving no new Android permissions or network access were introduced.

## Acceptance criteria

The feature is not complete merely because `.dwg` is recognized by extension. It is complete only when a real binary DWG is parsed on-device, its supported geometry is drawn, unsupported content is reported honestly, the DXF path still passes, and the release build remains within an explicitly measured size budget.
