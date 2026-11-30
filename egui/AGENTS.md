# stretching (egui frontend)

## build / test

- `cargo build --release`
- `cargo test --release`
- Linux needs xkbcommon, Wayland/X11 dev packages and a working Vulkan driver.
  wgpu on Linux uses Vulkan.
- `cargo check --target x86_64-pc-windows-msvc` is a quick Windows type check.

## layout

- `src/model.rs` — shared settings/messages format, per-category scheduler,
  single-instance lock. Keep it in sync with the gpui frontend.
- `src/app.rs` — dashboard, reminder viewport, tray commands, repaint cadence.
- `src/ui.rs` — minimal black theme, Inter fonts, custom-drawn icons, buttons/chips.
- `src/tray.rs` — tray icon and menu. Target-specific: Windows/macOS use
  `tray-icon` default support, Linux uses its `ksni` feature.
- `src/icon.rs` — generated RGBA app/tray icon.
- `assets/fonts/` — Inter only, OFL.

## conventions and gotchas

- wgpu's Vulkan backend is enabled by the direct `wgpu` dependency in
  `Cargo.toml`. Removing it makes Linux fail with `NoSupportedDeviceFound`.
- Settings JSON is shared with the GPUI frontend. Keep it camelCase and
  backward-compatible. Per-category intervals are authoritative;
  `reminderIntervalMinutes` is the legacy field, saved as the shortest enabled
  interval.
- Scheduling is per category. Snooze only postpones the active category.
- Tray behavior: Windows/macOS close hides to the tray; Linux shows a tray icon
  where a StatusNotifierItem host exists, but close still quits so a missing
  tray host cannot trap the window.
- Per-category intervals are edited on each category row, not in a global
  settings row.
- Keep the resource profile: one repaint per second while focused and counting
  down, five seconds while unfocused, and no repaint requests while paused or a
  reminder is open. No idle animations.
- Reminder popup is an immediate egui viewport; keep it out of the taskbar and
  destroy it on dismiss instead of keeping it alive.
- This frontend is the minimal black variant. Keep the layout sparse: black
  background, one accent color, thin separators, no cards or gradients.
