# mgx web demo

A static page that parses Age of Empires II recordings entirely in the browser.
The recording never leaves the machine — `mgx` is compiled to WebAssembly.

## Run locally

A static server is required: browsers block ES modules and WebAssembly on
`file://`, so **double-clicking `index.html` will not work**. The page detects
this and shows a hint.

Windows: double-click `serve.bat` (or run `python -m http.server 8000` in this
folder) and open <http://localhost:8000/>.

macOS / Linux:

```sh
./serve.sh          # or: python3 -m http.server 8000
```

## Rebuild the WebAssembly package

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130   # must match wasm/Cargo.toml
./demo/build.sh
```

`demo/pkg/` is committed so the page can be served (e.g. from GitHub Pages)
without a build step. Regenerate it whenever `mgx` or `wasm/` changes.

## What it uses

- `wasm/src/lib.rs` exposes `parse_recording` and `render_map_png`.
- `mgx::draw_map_png` produces the minimap without touching the filesystem.
