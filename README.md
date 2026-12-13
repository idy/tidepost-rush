# Tidepost Rush · 潮汐快递

Recover the stolen letters with Pip, a mechanical sea otter, in a single-player 3D arcade FPS. Each few-minute delivery crosses three coastal arenas and ends with a duel against the Crown Squid. Chain hits, dodge with a surf dash and reflect incoming fire with a tide pulse. Choose a delivery perk between routes. The first release targets Gizlet OS handhelds and the Gizlet browser player, with English and Simplified Chinese.

## Build

Use Rust 1.88 or newer, Cargo, CMake, Clang, pkg-config, Python 3.11+ and raylib's desktop prerequisites. Install Command Line Tools and Homebrew packages `cmake pkg-config python zig squashfs` on macOS, or their equivalents and X11 and OpenGL development headers on Linux. Use `rustup target add aarch64-unknown-linux-gnu wasm32-unknown-emscripten`. Point `GIZLET_RAYLIB_LIB` at the ARM64 Gizlet OS Runtime 1 library directory and source Emscripten's `emsdk_env.sh` for web builds.

- `./scripts/dev.sh run --release` plays the desktop version.
- `./scripts/dev.sh build --release` builds a local executable.
- `./scripts/dev.sh test` exercises the rules without a graphics device.
- `./scripts/dev.sh web` builds the browser game and `./scripts/dev.sh test-web` checks the player.
- `./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten` writes the two Store packages under `dist/`.

`src/main.rs` owns the game loop. `gizlet.toml` defines the listing and packages. Use the local Gizlet hosted publishing workflow and verify the exact build before promotion. The GitHub repository is private source backup.

## Controls

Use the left stick to move and the right to aim. With the D-pad or WASD, move forward and back and turn left and right. L1/R1 (Q/E) strafe. A (Space/Enter/K) fires and confirms. B (Backspace/J) dashes or returns. X (I) triggers a tide pulse and Y (U) turns toward a threat. Start (P) pauses. Select (O) changes the language in menus.

See [LICENSE](LICENSE) and [ASSETS.md](ASSETS.md).
