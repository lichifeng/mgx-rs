# mgx

`mgx` parses **Age of Empires II** recorded games (`.mgl`, `.mgx`, `.mgz`). It extracts
game metadata, players, chat, age-up times, winner information and MD5/GUID identifiers,
and can render a minimap PNG. It is available both as a Rust library and as a small CLI.

## Supported recordings

| Format | Extension | Status |
| --- | --- | --- |
| Age of Kings | `.mgl` | supported |
| The Conquerors 1.0 / 1.0c | `.mgx` | supported |
| UserPatch up to 1.5 | `.mgz` | supported |
| HD Edition / Definitive Edition | `.aoe2record` | detected and rejected |

Multi-chapter recordings are supported. Damaged recordings (truncated, zero-padded or
carrying trailing non-game data) are parsed best-effort in release builds; see
`Parser::parse_to` below.

## Requirements

- Rust **1.88+** (the crate uses edition 2024)
- A normal C toolchain for the `image` dependency

## CLI

```sh
cargo install --path .
mgx <RECORD_PATH> [OPTIONS]
```

```text
A parser for Age of Empires II recorded games.

Usage: mgx [OPTIONS] <RECORD_PATH>

Arguments:
  <RECORD_PATH>  Path to the record file. Only AoK(.mgl)/AoC(.mgx)/UP1.5(.mgz) are supported

Options:
  -m <MAP>               Generate a map image as a .png image. Rotated 45° counterclockwise and change height to 50% to get a in-game look
  -j, --json             Dump game info into a JSON string
      --zh               Use Chinese language for output
      --header <HEADER>  Dump header section to specified file
      --body <BODY>      Dump body section to specified file
  -h, --help             Print help
  -V, --version          Print version
```

Examples:

```sh
mgx game.mgz                      # short summary
mgx game.mgz --zh                 # short summary, Chinese translations
mgx game.mgz -j > game.json       # full record as JSON
mgx game.mgz -m map.png           # minimap (PNG output only)
mgx game.mgz --header h.bin --body b.bin   # raw sections, useful when debugging
```

## Web demo

`demo/` contains a static page that parses recordings entirely in the browser via
WebAssembly — the file never leaves the machine:

```sh
python -m http.server 8000 --directory demo
# open http://localhost:8000/
```

On Windows, `demo\serve.bat` starts the server and opens the browser. Opening
`index.html` directly from disk does not work (browsers block ES modules and
WebAssembly on `file://`).

Drop a `.mgx` / `.mgz` / `.mgl` file to see the summary, players, raw JSON and the
minimap. Rebuild the wasm package with `./demo/build.sh`; see `demo/README.md`.

## Library

Add the crate:

```toml
[dependencies]
mgx = "0.2"
```

### Parse a file

```rust
use mgx::{draw_map, from_file, Lang};

fn main() -> Result<(), mgx::Error> {
    let (mut rec, parser) = from_file("path-to-record.mgz")?;

    // Decode in-game strings (encoding detected from the recording, GBK fallback)
    // and translate numeric ids into readable strings. Both are one-shot/cheap.
    rec.convert_encoding();
    rec.translate(Lang::Zh); // or Lang::En, or "zh"/"en"

    println!("version: {:?}", rec.ver);       // Option<Version>
    println!("duration: {} ms", rec.duration);

    // Comprehensive JSON. `to_json` does not modify the record; `dump_json()`
    // is the `convert_encoding() + to_json()` convenience wrapper.
    let json = rec.to_json()?;

    // Minimap as PNG (only the image crate's PNG codec is enabled)
    draw_map(&rec, &parser, "map.png")?;
    std::fs::write("record.json", json)?;
    Ok(())
}
```

### Inspect a file before parsing

`open_file()` reads the bytes and prepares the parser without parsing. This keeps the raw
sections available even if parsing fails afterwards:

```rust
fn main() -> Result<(), mgx::Error> {
    let (mut rec, mut parser) = mgx::open_file("path-to-record.mgz")?;
    parser.dump_header("header.bin")?;
    parser.dump_body("body.bin")?;
    parser.parse_to(&mut rec)?;
    println!("md5: {}", parser.md5());
    println!("header bytes: {}", parser.header_data().len());
    Ok(())
}
```

### Parse a memory buffer

```rust
use mgx::{Parser, Record};

fn main() -> Result<(), mgx::Error> {
    let buffer = std::fs::read("path-to-record.mgz")?;

    // `Record::new(filename, filesize, last_modified_ms)`; metadata is display-only.
    let mut record = Record::new("record.mgz".to_string(), buffer.len(), 0);

    // Parsing only starts when `parse_to` is called.
    let mut parser = Parser::new(buffer)?;
    parser.parse_to(&mut record)?;

    record.convert_encoding();
    record.translate("en");
    println!("{}", record.to_json()?);
    Ok(())
}
```

### Error handling

All public entry points return `Result<T, mgx::Error>`. The enum is `#[non_exhaustive]`,
so keep a wildcard arm:

```rust
match mgx::from_file("game.mgz") {
    Ok((rec, _parser)) => println!("{}", rec.to_json()?),
    Err(mgx::Error::UnsupportedVersion) => eprintln!("HD/DE recordings are not supported"),
    Err(mgx::Error::TooSmall(bytes)) => eprintln!("file is only {bytes} bytes"),
    Err(error) => eprintln!("failed to parse: {error}"),
}
```

`parse_to` keeps everything decoded so far in the `Record` even when it returns an error,
so `open_file` + `parse_to` is the way to get partial data from a damaged file. Most
`Record` fields are `Option<T>`: check for `None` before use, and do not assume a field is
present just because parsing succeeded.

## License

MIT — see the `LICENSE` file in the repository.

## References

* <https://github.com/goto-bus-stop/recanalyst>
* <https://github.com/happyleavesaoc/aoc-mgz>
* <https://github.com/lichifeng/MgxParser>
* <https://github.com/stefan-kolb/aoc-mgx-format>
