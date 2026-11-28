# stretching

A Rust rewrite of the original Windows tray reminder, with two desktop
frontends. The shared idea is simple: a quiet countdown, four kinds of gentle
nudges, and no network, telemetry or account.

This fork keeps the original's reminder categories, message library, settings
schema and snooze rules, but replaces WinForms with Rust.

| GPUI frontend | egui frontend |
| --- | --- |
| <img src="gpui/docs/dashboard.png" width="420" alt="GPUI dashboard"> | <img src="egui/docs/dashboard.png" width="420" alt="egui dashboard"> |
| [`gpui/`](gpui) | [`egui/`](egui) |

| GPUI reminder | egui reminder |
| --- | --- |
| <img src="gpui/docs/reminder.png" width="420" alt="GPUI reminder"> | <img src="egui/docs/reminder.png" width="420" alt="egui reminder"> |
| [`gpui/`](gpui) | [`egui/`](egui) |

## the two frontends

- **`gpui/`** uses [GPUI](https://gpui.rs), Zed's GPU-accelerated UI framework.
  It is the closest visual match to a native desktop widget, with the original
  gpui port's layout and typography.
- **`egui/`** uses [egui](https://github.com/emilk/egui) on wgpu. The UI is drawn
  from scratch with egui primitives, hand-drawn icons, and the same Inter and
  Instrument Serif fonts. There are no image assets to load.

Both versions have:

- Posture, Stretch, Movement and Water reminders
- a live countdown, pause/resume, and "remind now"
- interval and snooze controls, category toggles, and category-colored cards
- custom messages in `messages.json`, reloadable without a restart
- a small always-on-top reminder window, created on demand
- single-instance startup through an advisory file lock
- wall-clock scheduling, so a reminder missed during sleep fires on wake
- no idle animations, no polling thread, and no repaint requests while paused
  or while a reminder is open

The two frontends read and write the **same** `settings.json` and
`messages.json`, so you can switch between them without losing your setup.

## run

Each frontend is a standalone Cargo project:

```sh
cd gpui
cargo run --release
```

```sh
cd egui
cargo run --release
```

On Linux, GPUI needs the usual xkbcommon, Wayland, X11 and Vulkan development
packages. The egui frontend needs xkbcommon, Wayland/X11 and a working Vulkan
driver for wgpu. See each frontend's README for the exact package list.

On Windows, the egui frontend uses wgpu's DX12 backend and the GPUI frontend uses
GPUI's MSVC backend. Both are standard `cargo build --release` targets in their
directories.

## data files

- **Linux:** `$XDG_DATA_HOME/stretching` or `~/.local/share/stretching`
- **macOS:** `~/Library/Application Support/Stretching`
- **Windows:** `%LOCALAPPDATA%\Stretching`

Set `STRETCHING_DATA_DIR` to override the location. The JSON formats are
documented in each frontend's README and match the original application.

## what changed from the original

- No tray icon. The dashboard is a normal window; closing it quits.
- Settings save immediately, with no separate Save/Cancel dialog.
- Reminders are separate small windows instead of a WinForms tool window.
- Lock-screen awareness is not implemented cross-platform. Sleep is handled by
  the wall-clock deadline.
- Single-instance startup exits quietly.

The original Windows application and its message library are by
[loving5](https://github.com/loving5/stretching), MIT licensed. See
[LICENSE](LICENSE).
