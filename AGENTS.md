# stretching fork

Two independent Cargo projects:

- `gpui/` — the minimal black GPUI frontend. Linux/Windows desktop, no tray.
- `egui/` — the minimal black egui + wgpu frontend. Has the tray icon and
  close-to-tray on Windows/macOS. This is the Windows build target.

Build and test from inside each directory:

```sh
cd gpui && cargo build --release && cargo test
cd egui && cargo build --release && cargo test --release
```

The two frontends share `settings.json` / `messages.json`. Per-category
intervals are authoritative. `reminderIntervalMinutes` is kept for
compatibility with the original app and is saved as the shortest enabled
interval. Keep the JSON keys camelCase and the migration behavior intact.

Release flow:

- push a tag matching `v*` (for example `v1.1.0`)
- `.github/workflows/release.yml` builds both frontends on Linux, builds only
  the egui frontend on Windows, and creates a GitHub release with the binaries
- `workflow_dispatch` runs the builds without creating a release

CI gotchas:

- Windows builds both `egui/` and `gpui/`. The GPUI Windows job uses the MSVC
  toolchain; keep it in the release workflow.
- Linux needs the Vulkan dev/runtime packages and the xkbcommon/Wayland/X11
  development packages.
- `egui/` needs wgpu's Vulkan backend on Linux. It is enabled by the direct
  `wgpu` dependency in `egui/Cargo.toml`; do not remove it.
- Generated screenshots under `docs/` are produced from a headless Xvfb run.
  Do not hand-edit them; regenerate them when the layout changes.
