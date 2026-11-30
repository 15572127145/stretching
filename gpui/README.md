# stretching

A calm, low-resource posture and movement reminder, rewritten in Rust with
[GPUI](https://gpui.rs) (Zed's GPU-accelerated UI framework).

This is a Rust port of [loving5/stretching](https://github.com/loving5/stretching),
the original Windows tray app. The reminder categories, message library, settings
schema and snooze rules are kept compatible.

This frontend is the minimal black version: a 400 × 440 window, one accent color,
thin separators, no cards or gradients. It has no tray icon; GPUI has no tray API.
The egui frontend is the one with the tray.

![dashboard](docs/dashboard.png)

![reminder](docs/reminder.png)

## what it does

- Four reminder categories: **Posture**, **Stretch**, **Movement**, **Water**
- A quiet dashboard with a live countdown instead of a tray menu
- A separate interval for each category, 1 to 240 minutes, changed in
  5-minute steps right on its row
- Snooze for 5, 10, 15 or 20 minutes
- Pause and resume with one click (or `space`)
- Random messages that avoid repeating the previous one
- Custom messages in `messages.json`, reloadable without a restart
- Sleep-friendly scheduling: reminders use wall-clock deadlines, so a missed
  deadline fires as soon as the machine wakes instead of being skipped
- Single instance via an advisory lock
- Local only: no accounts, telemetry, ads or network calls

## low resource by design

GPUI only redraws when something changes, and this app changes very little:

- while a countdown is visible, it repaints **once per second** (the timer itself
  is a single background task, not a polling loop)
- when the window is unfocused, it drops to **one repaint every five seconds**
- when paused, or while a reminder window is open, the countdown task stops
  completely
- no idle animations, no continuous polling, no hidden CPU spinner
- the reminder window is created when needed and destroyed on dismiss, instead of
  staying alive in the background

The reminder logic uses one wall-clock deadline, so there are no accumulating
timer errors and no wakeups while paused.

## build

GPUI links against the system graphics stack. On Debian/Ubuntu:

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  libx11-dev libxcb1-dev libxkbcommon-x11-dev libfontconfig1-dev libvulkan-dev
```

Then:

```sh
cargo run --release
```

A debug build works too:

```sh
cargo run
```

The bundled [Inter](https://rsms.me/inter/) font is included under the SIL Open
Font License. The line icons are from [Feather](https://feathericons.com) (MIT).

### xattr patch

`Cargo.toml` carries a small `[patch.crates-io]` entry for `xattr`. Recent
`libc` releases removed `ENOATTR`, which breaks `xattr 0.2.3` on Linux. The
vendored copy maps it to `ENODATA` on Linux, matching what the original crate
intended.

## using it

The dashboard opens in the center of the primary display. The reminder appears
bottom-right as a small always-on-top notification.

| action | how |
| --- | --- |
| pause / resume | click **Pause**, or press `space` |
| show a reminder now | click **Now**, or press `r` |
| dismiss a reminder | **Done**, `esc`, `enter` or `space` |
| snooze a reminder | **Snooze**, or press `s` |
| change a category interval | `-` / `+` on that category's card |
| edit messages | edit `messages.json`, then **Reload messages** |

Closing the dashboard quits the app.

## files

Settings and messages live next to each other:

- **Linux:** `$XDG_DATA_HOME/stretching` or `~/.local/share/stretching`
- **macOS:** `~/Library/Application Support/Stretching`
- **Windows:** `%LOCALAPPDATA%\Stretching`

Set `STRETCHING_DATA_DIR` to override the location, which is handy for testing.

`settings.json` uses the same camelCase shape as the original:

```json
{
  "reminderIntervalMinutes": 30,
  "postureIntervalMinutes": 30,
  "stretchIntervalMinutes": 45,
  "movementIntervalMinutes": 60,
  "waterIntervalMinutes": 90,
  "snoozeMinutes": 5,
  "postureEnabled": true,
  "stretchEnabled": true,
  "movementEnabled": true,
  "waterEnabled": true
}
```

`postureIntervalMinutes`, `stretchIntervalMinutes`, `movementIntervalMinutes`
and `waterIntervalMinutes` are the real schedules. The older
`reminderIntervalMinutes` field is kept for compatibility with the original
app and is saved as the shortest enabled interval. Old files that only have
`reminderIntervalMinutes` migrate to the same interval on every category.

`messages.json` is an object with a string array per category. Missing
categories fall back to the built-in messages. An empty array means that category
will not be scheduled, but the built-in fallback message is still available if
every category is empty:

```json
{
  "movement": ["a custom nudge", "another one"],
  "posture": ["sit like you mean it"],
  "stretch": ["reach for the ceiling"],
  "water": ["sip sip"]
}
```

## differences from the original

- GPUI has no tray-icon API, so this frontend has no notification-area icon and
  closing the dashboard quits. The egui frontend has the tray icon.
- The layout is the compact black one shared with the egui frontend, without a
  tray and without the colored card treatment.
- Single-instance startup exits quietly instead of showing a second-window
  warning.
- Lock-screen awareness is not implemented cross-platform. Suspended sessions
  are handled naturally by the wall-clock deadline.
- The settings form is folded into the dashboard and saves immediately; there is
  no separate Save/Cancel dialog.

## see also

A second implementation of the same app using **egui + wgpu** instead of GPUI
lives in `../stretching-egui` in this workspace.

## license

MIT. The original application and its message library are
Copyright (c) 2026 loving5. See [LICENSE](LICENSE).
