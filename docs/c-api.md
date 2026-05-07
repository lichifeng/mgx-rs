# mgx C API

C-compatible static library for parsing Age of Empires II recorded game files
(.mgl / .mgx / .mgz) and outputting structured JSON.

## Building

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) 1.70+

### Build the static library

```sh
cargo build --lib --release
```

Output: `target/release/mgx.lib` (Windows) or `target/release/libmgx.a` (Unix).

> **Minimizing library size:** The default build includes minimap rendering
> dependencies (`image`, `imageproc` ~28 MB). If you only need JSON parsing,
> disable the default feature:
>
> ```sh
> cargo build --lib --release --no-default-features
> ```
>
> This produces a **~14 MB** static library instead of ~42 MB.

## API Reference

### `mgx_parse_file`

```c
char* mgx_parse_file(const char* path, const char* lang);
```

Parse a recorded game file and return the result as a JSON string.

**Parameters:**
- `path` — Null-terminated file path to an `.mgl`, `.mgx`, or `.mgz` file.
- `lang` — Translation language for game identifiers (civ, map, speed, etc.):
  - `"en"` — English
  - `NULL`, `""`, or any other value — Chinese (default)

**Returns:**
- A heap-allocated JSON string on success.
- `NULL` on error (file not found, unsupported format, parse failure).

**Ownership:**
The caller owns the returned string and **must** free it with
[`mgx_free_string`](#mgx_free_string).

> **Note:** Player names, chat messages, and instructions are always decoded
> from the detected encoding (GBK, Big5, Shift_JIS, etc.) into UTF-8,
> regardless of the `lang` setting. Only game identifiers (civ, map name,
> game type, speed, victory condition, etc.) are affected by translation.

---

### `mgx_parse_bytes`

```c
char* mgx_parse_bytes(const unsigned char* data, size_t len, const char* filename, const char* lang);
```

Parse a recorded game from an in-memory byte buffer and return the result as a
JSON string.

**Parameters:**
- `data` — Pointer to the raw file bytes.
- `len` — Number of bytes in the buffer.
- `filename` — Null-terminated name for display/metadata purposes; can be
  `NULL` (a default name is used).
- `lang` — Translation language; see [`mgx_parse_file`](#mgx_parse_file).

**Returns:**
- A heap-allocated JSON string on success.
- `NULL` on error.

**Ownership:**
The caller owns the returned string and **must** free it with
[`mgx_free_string`](#mgx_free_string).

---

### `mgx_free_string`

```c
void mgx_free_string(char* ptr);
```

Free a string previously returned by [`mgx_parse_file`](#mgx_parse_file) or
[`mgx_parse_bytes`](#mgx_parse_bytes).

**Parameters:**
- `ptr` — Pointer previously returned by a `mgx_parse_*` function, or `NULL`.
  Passing `NULL` is safe and does nothing.

---

## Usage Examples

### Minimal C example

```c
#include <stdio.h>
#include <stdlib.h>

/* mgx API declarations */
char* mgx_parse_file(const char* path, const char* lang);
void  mgx_free_string(char* ptr);

int main(int argc, char* argv[]) {
    if (argc < 2) {
        fprintf(stderr, "Usage: %s <record.mgx>\n", argv[0]);
        return 1;
    }

    const char* lang = (argc >= 3) ? argv[2] : "en";
    char* json = mgx_parse_file(argv[1], lang);
    if (!json) {
        fprintf(stderr, "Failed to parse: %s\n", argv[1]);
        return 1;
    }

    printf("%s\n", json);
    mgx_free_string(json);
    return 0;
}
```

Compile (MSVC):
```cmd
cl.exe example.c mgx.lib
```

Compile (MinGW / GCC):
```sh
gcc example.c -o example -L. -lmgx -lws2_32 -luserenv -lbcrypt -lntdll
```

### C++ example with string

```cpp
#include <iostream>
#include <memory>
#include <string>

extern "C" {
    char* mgx_parse_file(const char* path, const char* lang);
    char* mgx_parse_bytes(const unsigned char* data, size_t len, const char* filename, const char* lang);
    void  mgx_free_string(char* ptr);
}

struct MgxStringDeleter {
    void operator()(char* p) const noexcept { mgx_free_string(p); }
};
using MgxJson = std::unique_ptr<char, MgxStringDeleter>;

MgxJson parse_file(const std::string& path, const std::string& lang = "en") {
    return MgxJson{ mgx_parse_file(path.c_str(), lang.c_str()) };
}

MgxJson parse_bytes(const std::vector<unsigned char>& data, const std::string& name, const std::string& lang = "en") {
    return MgxJson{ mgx_parse_bytes(data.data(), data.size(), name.c_str(), lang.c_str()) };
}

int main() {
    auto json = parse_file("game.mgx", "zh");  // Chinese translation
    if (!json) { ... }
    std::cout << json.get() << std::endl;
}
```

### CMake integration

```cmake
cmake_minimum_required(VERSION 3.16)
project(my-tool)

add_library(mgx STATIC IMPORTED)
set_target_properties(mgx PROPERTIES
    IMPORTED_LOCATION "${CMAKE_SOURCE_DIR}/path/to/mgx.lib"
)

add_executable(my-tool main.c)
target_link_libraries(my-tool PRIVATE mgx)

# Windows: link system libraries required by Rust
if(WIN32)
    target_link_libraries(my-tool PRIVATE ws2_32 userenv bcrypt ntdll)
endif()
```

### JSON output structure

The returned JSON contains all parsed game data. Key fields:

| Field | Type | Description |
|-------|------|-------------|
| `parser` | string | Parser identifier and version |
| `md5` | string | MD5 hash of the raw file |
| `filename` | string | Name of the parsed file |
| `filesize` | number | File size in bytes |
| `guid` | string | Unique game identifier |
| `ver` | string | Game version (`AoC`, `UP15`, etc.) |
| `speed` | string | Game speed (`Normal`, `Fast`, etc.) |
| `duration` | number | Game duration in milliseconds |
| `totalplayers` | number | Total player count (includes GAIA) |
| `mapsize` | string | Map size description |
| `mapname` | string | Map name |
| `poplimit` | number | Population limit |
| `fogofwar` | bool | Fog of war enabled |
| `instantbuild` | bool | Instant build enabled |
| `enablecheats` | bool | Cheats enabled |
| `ismultiplayer` | bool | Multiplayer game |
| `victorytype` | string | Victory condition |
| `matchup` | number[] | Team composition (e.g. `[4,4]` for 4v4) |
| `teams` | number[][] | Team member assignments |
| `haswinner` | bool | Winner detection available |
| `chat` | object[] | Chat messages with timestamps |
| `players` | object[] | Array of 9 player slots (0 = GAIA, 1-8 = players) |

Each player object includes:

| Field | Type | Description |
|-------|------|-------------|
| `slot` | number | Slot index (0-8) |
| `index` | number | Player index |
| `name` | string | Player name (UTF-8) |
| `civ` | string | Civilization name |
| `colorid` | number | Player color ID |
| `teamid` | number | Team ID |
| `winner` | bool | `true` if this player won |
| `feudaltime` | number | Time to Feudal Age (ms) |
| `castletime` | number | Time to Castle Age (ms) |
| `imperialtime` | number | Time to Imperial Age (ms) |
| `initfood` | number | Starting food |
| `initwood` | number | Starting wood |
| `initstone` | number | Starting stone |
| `initgold` | number | Starting gold |
| `initpop` | number | Starting population |
| `initcivilian` | number | Starting civilian units |
| `initmilitary` | number | Starting military units |

## Error handling

All `mgx_parse_*` functions return `NULL` on any error (invalid path, corrupt
file, unsupported version, etc.). There is no error message retrieval in the
current API. Check for `NULL` and handle accordingly.

## Limitations

- Only supports AoK (`.mgl`), AoC 1.0 / 1.0c (`.mgx`), and UserPatch 1.5
  (`.mgz`) formats.
- HD Edition (`.mgx2`) and Definitive Edition (`.aoe2record`) are **not**
  supported.
- Winner detection only works reliably for balanced 2-sided games.
- The library is **not thread-safe**. Concurrent calls to `mgx_parse_*`
  from multiple threads may cause undefined behavior.
