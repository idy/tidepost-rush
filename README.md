# Tidepost Rush · 潮汐快递

[Gizlet Store](https://gizlet.io/idy/tidepost-rush) · [Play online](https://gizlet.io/play/gizlet.io/idy/tidepost-rush) · [Builds](https://github.com/idy/tidepost-rush/actions/workflows/hosted-ci.yml)

Recover the stolen letters with Pip, a mechanical sea otter, in a single-player 3D arcade FPS. Each few-minute delivery crosses three coastal arenas and ends with a duel against the Crown Squid. Chain hits, dodge with a surf dash and reflect incoming fire with a tide pulse. Choose a delivery perk between routes. The first release targets Gizlet OS handhelds and the Gizlet browser player, with English and Simplified Chinese.

## Build

Use Rust 1.88 or newer, Cargo, CMake, Clang, pkg-config, Python 3.11+ and raylib's desktop prerequisites. Install Command Line Tools and Homebrew packages `cmake pkg-config python zig squashfs` on macOS, or their equivalents and X11 and OpenGL development headers on Linux. Use `rustup target add aarch64-unknown-linux-gnu wasm32-unknown-emscripten`. Point `GIZLET_RAYLIB_LIB` at the ARM64 Gizlet OS Runtime 1 library directory and source Emscripten's `emsdk_env.sh` for web builds.

- `./scripts/dev.sh run --release` plays the desktop version.
- `./scripts/dev.sh build --release` builds a local executable.
- `./scripts/dev.sh test` exercises the rules without a graphics device.
- `./scripts/dev.sh web` builds the browser game. Install Node.js, run `npm ci --prefix web` and `web/node_modules/.bin/playwright install chromium`, then use `./scripts/dev.sh test-web` to exercise both the standalone and sandboxed player.
- `./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten` writes the two Store packages under `dist/`.

`src/main.rs` owns the game loop. `src/game.rs` simulates the ten waves, checkpoints and the boss. `src/mesh.rs`, `src/cast.rs` and `src/port.rs` build static geometry. `src/draw.rs` runs the cel shading pass, then `src/ui.rs` draws the bilingual HUD at native resolution. `src/audio.rs` streams the score. `python3 tools/score.py` regenerates the audio using FFmpeg. The shipped audio is ready to play without those tools.

## Release workflow

GitHub Actions runs the Rust tests, builds the ARM64 and browser packages, and checks standalone and embedded browser play. Pull requests and manual runs only test and package. A push to `main` also uploads the verified pair to the [existing Store listing](https://gizlet.io/idy/tidepost-rush) using GitHub OIDC. No publishing key is stored in this repository.

Gizlet assigns the next development build number to the base version in `gizlet.toml`. The publisher promotes a specific ready build to stable in the Gizlet publish console after checking both targets. The hosted workflow cannot move the stable pointer or create a GitHub Release.

## Controls

Use the left stick to move and the right to aim. With the D-pad or WASD, move forward and back and turn left and right. L1/R1 (Q/E) strafe. A (Space/Enter/K) fires and confirms. B (Backspace/J) dashes or returns. X (I) triggers a tide pulse and Y (U) turns toward a threat. R2 (C) and L2 (Z) also fire and pulse. Start (P) pauses. Select (O) changes the language in menus. Turn off shake and controller rumble together in the pause menu. The high score, language and settings persist in the profile.

## Validation

Set `TIDE_CAPTURE` to an output directory and run `./scripts/dev.sh run --release` on desktop for the scene captures and the controller replay in `src/replay.rs`. It runs through all three arenas and ends with the delivery score. Use `GIZLET_LANG=zh-CN` for Chinese. Vary `TIDE_SIZE` between `640x480`, `1024x768` and `1136x640`. Set `TIDE_LITE=1` to use the handheld 3D pixel budget.

For the rotating camera benchmark, set `TIDE_BENCH=480` instead of `TIDE_CAPTURE`. The benchmark discards 60 warm-up frames per arena, runs without a frame cap, and reports total frame timings and 3D submission counts. Hidden desktop runs are for regression comparisons. Check physical buttons, audio, rumble, pacing and return to Launcher separately on a handheld.

See [LICENSE](LICENSE) and [ASSETS.md](ASSETS.md).
