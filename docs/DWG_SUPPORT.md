# Native DWG support

Gander now routes `.dwg` files to the existing 2D drawing viewer. The original binary is read
in memory by the bundled Rust/WebAssembly parser; no DXF file is written to storage and no
network request is made.

## Pipeline

1. Android opens the original content URI through the existing read grant and serves its bytes
   from Gander's local document endpoint.
2. `drawing-dwg.js` loads the local WebAssembly module only for a DWG.
3. The module uses acadrust 0.6.9 `DwgReader` over an in-memory seekable stream, with a
   decompression budget, then writes an in-memory ASCII DXF representation.
4. The existing `drawing-dxf.js` reader maps supported entities into Gander's drawing sketch;
   `drawing.js` renders it on the canvas.
5. DXF files keep their original reader and code path.

The in-memory DXF is an implementation bridge, not a user-visible conversion. It lets Gander
reuse its established renderer while keeping the input file untouched.

## Current limits

- The parser's advertised DWG version range is R12 through R2018+; entity availability and
  rendering coverage vary by file and entity type.
- Gander's renderer is 2D. 3D solids, external references, embedded pictures and unsupported
  entities are not guaranteed to appear.
- This is read-only viewing. It does not edit or save DWG files.
- Input is limited to 64 MiB and the parser's decompressed section budget to 256 MiB. The
  generated DXF text is limited to 128 MiB.
- The DWG reader runs in WebAssembly in the local WebView. No new Android storage or network
  permission is introduced.

## Build and tests

The Android build runs `wasm-pack build` and packages the generated files from
`app/build/generated/dwg-wasm`. A local build therefore needs Rust stable, the
`wasm32-unknown-unknown` target and `wasm-pack`.

The Rust crate has an in-memory round-trip test which creates a small DWG with acadrust's writer,
then opens those bytes with the same reader entry point and checks the resulting DXF stream.
The browser CI generates a native DWG fixture and exercises the worker-to-canvas path in
Chromium. It also downloads the independently authored AutoCAD 2013 arc sample documented in
`tests/fixtures/EXTERNAL_DWG.md` and attempts to open it through the same viewer. An Android
device test is still needed before this feature should be considered release-ready.

## Licensing

The parser is acadrust 0.6.9, MPL-2.0. Its DWG implementation includes code adapted from
ACadSharp, Copyright (c) 2021 Albert Domenech, under MIT. The full license and upstream
third-party notice are included in the app assets as `acadrust-MPL-2.0.txt` and
`acadrust-THIRD_PARTY_NOTICES.md`. Transitive dependency licensing must be checked against
the resolved Cargo dependency graph for each release.
