# mgx web demo

A static page that parses Age of Empires II recordings entirely in the browser.
The recording never leaves the machine — `mgx` is compiled to WebAssembly.

## Run locally

From the repository root:

```sh
python -m http.server 8000 --directory demo
# open http://localhost:8000/
```

A static server is required (opening `index.html` from the filesystem will not
load the ES module / wasm).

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
