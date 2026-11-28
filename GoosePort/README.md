# GoosePort — Desktop Goose: Rust core + C++ Win32 host + .dll mods

```
host/        C++ (Win32, Direct2D): overlay window, input, drawing, audio, cursor
goose-core/  Rust staticlib: simulation, config, mod loader, C ABI (ffi.rs)
goose-sdk/   Rust: C-ABI types + export_mod! macro for Rust mods
sdk-cpp/     C ABI header + goose_mod.h for C++ mods
mods/        example-hat (Rust), example-bowtie-cpp (C++)
```

## Build in Visual Studio 2026 (recommended)
Open `GoosePort.slnx` (new solution format; VS 2026, or VS 2022 17.13+), pick **x64** + Debug/Release, Build Solution.
Rust projects are Makefile projects: VS just runs `cargo build` for them; the C++ projects use MSVC.
- `vs/goose-core.vcxproj` -> `cargo build -p goose-core` -> `target\<debug|release>\goose_core.lib`
- `vs/mod-example-hat.vcxproj` -> `cargo build -p example-hat`, copies the dll to `bin\<cfg>\mods\`
- `vs/goose.vcxproj` -> C++ host, links the Rust lib, output `bin\<cfg>\goose.exe`
- `vs/mod-example-bowtie.vcxproj` -> C++ mod, output `bin\<cfg>\mods\example-bowtie.dll`
Rust must be on PATH (restart VS after installing rustup). CLI: `msbuild GoosePort.slnx /p:Configuration=Release /p:Platform=x64`.

## Build with CMake (alternative; Windows, Rust + CMake installed)
```
cmake -B build -G "Visual Studio 17 2022"
cmake --build build --config Release
```
Result in `build/Release/`: `goose.exe`, `config.goos`, `mods/*.dll`.
Put the original `Assets/Sound/NotEmbedded/*.mp3` next to the exe for sound.
Hold **ESC** ~3 s to quit. Log: `goose.log`.

If Corrosion target names differ on your version, check `cmake --build build --target help`.
If linking `goose_core` fails, run `cargo rustc -p goose-core -- --print native-static-libs`
and add the listed libs to `target_link_libraries`.

## Mods
A mod is a `.dll` in `mods/`, written in **Rust or C++**, and it **must declare its language**
(`lang` field of the exported vtable). The host rejects a dll with a wrong API version,
a missing `goose_mod_entry` export, or an undeclared/unknown language, and logs why.

Each frame the host calls `on_tick(ctx)`: the mod reads a snapshot of the goose + input and can
- draw on top of the goose (`ellipse / line / rect`),
- emit events (sound, move cursor),
- send commands to the AI (`SET_SPEED_MUL`, `FORCE_TASK`).

### Rust mod
```toml
[lib]
crate-type = ["cdylib"]
[dependencies]
goose-sdk = { path = "../../goose-sdk" }
```
```rust
use goose_sdk::*;
fn on_load(_h: &HostApi) {}
fn on_tick(ctx: &TickCtx) { ctx.draw(DrawCmd::ellipse(ctx.goose.head, Vec2::new(5.0, 5.0), 0xFFFF0000)); }
export_mod!(name: "my-mod", on_load: on_load, on_tick: on_tick);   // declares lang = Rust
```

### C++ mod
```cpp
#include "sdk-cpp/goose_mod.h"
static void on_load(const GooseHostApi*) {}
static void on_tick(const GooseTickCtx* c) { goose::draw(c, goose::ellipse(c->goose.head, {5,5}, 0xFFFF0000)); }
GOOSE_EXPORT_MOD("my-mod", on_load, on_tick)                       // declares lang = C++
```
Build as SHARED library (see `example_bowtie` in CMakeLists.txt).

### Rules
- Only the C ABI crosses the boundary (types in `goose_api.h` / `goose-sdk`); any compiler/version works.
- Bump `API_VERSION` / `GOOSE_API_VERSION` on any struct change, in both places.
- Panics/exceptions are caught inside the mod wrappers and never reach the host.
- Mods are loaded in alphabetical order and draw in that order, on top of the goose.

## Matches the original game
The behaviour is a port of `TheGoose.cs` / `MainGame.cs`: fixed 120 Hz physics, the same rig and
drawing order (grey outline pass, white fill pass, orange beak, two eyes, orange feet, dithered
shadow), aliased GDI-style rendering, foot stepping with cubic easing, the same tasks
(Wander, TrackMud with footprints, meme / "Not-epad" / donate windows, NabMouse with cursor
clipping), the shuffled task deck (first a muddy-feet run, then a meme window; attacks only if
`CanAttackAtRandom=True`), sounds (honk on every task change, pat on every step, bite, mud,
optional music) and the ESC "evict goose" bar. Clicking next to the goose makes it nab the mouse.
Closing one of its windows makes it angry (nab) too. Like the original it is not DPI-aware.

Put the original `Assets\` folder (Images\Memes, Images\OtherGfx\DonatePage.png, Sound\NotEmbedded\*.mp3,
optional Sound\Music\Music.mp3) next to goose.exe. The three pat sounds are already included.
Meme windows without local images in `Assets\Images\Memes` stay grey (the original's URL fallback is not ported).

## TODO / differences
- Written without compiling the C++/Windows side end to end: expect small fixes.
- Window sizes: image 400x400 and Not-epad 200x150 as in the original; the donate window is assumed 318x404.
- Perf: the whole work area is re-blitted each frame; a dirty rect around the goose would help on 4K.
