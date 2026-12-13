# Tidepost Rush

Keep the sea routes playable with the handheld controls and an offline Gizlet OS installation. See [README](README.md) for design, setup, inputs and the file map. The project follows [gizlet/skill](https://github.com/gizlet/skill) at 620891b.

- Run `./scripts/dev.sh test` before each commit. `./scripts/dev.sh build` builds the desktop preview and `./scripts/dev.sh run` plays it. Check changes at 640×480, 1024×768 and widescreen.
- Preserve Gizlet device-input mappings and `GIZLET_SWAP_AB`. Follow `GIZLET_LANG` and use `GIZLET_SAVE_DIR` for personal state.
- Test `./scripts/dev.sh web` in the player and `./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten` after changes to the final assets, manifest or build scripts.
- Keep the application id, saves and targets compatible. This is a hosted release from this computer. Source pushes do not publish packages. Keep the version plain and promote only the intended checked build through gizlet-publish.
- Maintain the controls, build notes and credits alongside the implementation. Ship only redistributable dependencies and assets, with their license notices in the package.
- Keep the geometry upload outside the frame loop and the 3D pass before the HUD. Use the replay and benchmark in the README to check gameplay, cost and visual changes. When translating or adding UI, refresh the bundled font subset using the codepoints in `src/ui.rs`.
