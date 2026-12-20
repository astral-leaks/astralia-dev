# mizuki

Windows x64 client library, `Astrolabe.dll` route adapter, and command-line tool.

## Build

Requires CMake 3.20+, a C++17 compiler, Capstone 5, nlohmann/json, and Rust/Cargo (`x86_64-pc-windows-gnu` target) for `client-patch/`.

Use a matching client executable, `dump.cs` and `stringliteral.json`. Keep the two metadata files together.

```sh
pacman -S --needed mingw-w64-ucrt-x86_64-{gcc,cmake,ninja,capstone,nlohmann-json}
cmake -S . -B build -G Ninja -DCMAKE_BUILD_TYPE=Release \
  -DMIZUKI_DUMP="<path-to-dump.cs>" \
  -DMIZUKI_EXE="<path-to-client.exe>"
cmake --build build --parallel
```

To build the integrated `Astrolabe.dll` adapter (`ext.dll`) from `client-patch/` using the generated headers:

```sh
cd client-patch
MIZUKI_GENERATED_DIR=../build/generated \
  cargo build --release --locked --target x86_64-pc-windows-gnu
```

## Outputs

| File | Purpose |
| --- | --- |
| `build/mizuki.dll` | Standalone client library for a compatible host |
| `build/mizuki.exe` | Screen presets and map warp bridge |
| `build/mizuki/metadata/` | Beyond export data |
| `client-patch/target/x86_64-pc-windows-gnu/release/ext.dll` | Integrated `Astrolabe.dll` adapter |

The host includes `client-patch/client.hpp` and calls `mizuki_start()` and `mizuki_screen_resolution_start()`. The library uses the `mizuki/` directory beside the host executable unless `MIZUKI_ROOT` specifies an absolute path.

`client-patch/` is self-contained (all source-built, no prebuilt binaries). `Cargo.toml` and `Cargo.lock` define and pin the Rust dependencies, `astrolabe.exports` lists the forwarded exports for `Astrolabe_orig.dll`, and `server_public_key.bin` / `sdk_public_key.xml` provide the public keys embedded at compile time.

## Environment Variables

- `MIZUKI_DISPATCH_URL`: Local loopback HTTP dispatch URL (`http://127.0.0.1:<port>`)
- `MIZUKI_ROOT`: Absolute path to runtime state directory
- `MIZUKI_LOG`: Optional log file path
- `MIZUKI_MODE`: Set to `probe` for RSA site check mode

## Usage

Press F8 or the forward mouse button to toggle the menu. Press Esc to close it.

Run `mizuki.exe 2` for 16:9 or `mizuki.exe --plan 2` to preview the dimensions. Presets 1–5 select the monitor ratio, 16:9, 4:3, 21:9 and 3:2. Map teleport bridge uses `publish` and `take`.

## Updates

Rebuild with matching inputs for each client version. The build uses `roles.json` to match type layouts and generates version-specific headers under `build/generated/`. A missing or ambiguous layout stops the build. Structural changes may require an updated template.
