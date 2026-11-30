# stretching (gpui frontend)

## build / test

- `cargo build --release`
- `cargo test`
- On Linux this needs the GPUI system stack: xkbcommon, Wayland/X11, fontconfig dev packages, and a working Vulkan driver. See `README.md`.
- `vendor/xattr` is a required patch for recent `libc`; do not remove it from `Cargo.toml`.

## layout

- `src/model.rs` — settings/messages, per-category scheduler, single-instance lock.
- `src/dashboard.rs` — main window and controls.
- `src/reminder.rs` — separate always-on-top reminder window.
- `src/theme.rs` / `src/assets.rs` — palette and SVG asset loader.
- `assets/icons/` — only files listed in `src/assets.rs` are used.
- `assets/fonts/` — Inter only, OFL.

## conventions and gotchas

- No tray icon here. GPUI has no tray API, and this frontend quits when the
  dashboard closes. The egui frontend owns the tray behavior.
- This is the minimal black variant: 400 × 440, thin separators, one accent
  color, no cards or gradients.
- Settings are shared with the egui frontend. Keep JSON camelCase and
  backward-compatible. Per-category intervals are authoritative;
  `reminderIntervalMinutes` is the legacy field and is saved as the shortest
  enabled interval.
- Scheduling is per category, with one wall-clock deadline each. The next
  reminder is the earliest enabled category. Snooze only postpones the active
  category.
- Keep the resource profile: one repaint per second while focused and counting
  down, five seconds while unfocused, and no countdown task while paused or a
  reminder is open. No idle animations.
- Maintain parity with the egui frontend for behavior and data files. The
  Windows release should build the GPUI frontend with MSVC, not only egui.
