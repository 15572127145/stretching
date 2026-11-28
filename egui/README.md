# stretching · egui edition

The second implementation of **stretching**, built with
[egui](https://github.com/emilk/egui) and wgpu instead of GPUI.

Same reminder language, same settings and message files, same keyboard shortcuts.
The UI is drawn from scratch with egui primitives: hand-drawn icons, Inter and
Instrument Serif typography, and a fixed 440 × 720 card layout.

![dashboard](docs/dashboard.png)

![reminder](docs/reminder.png)

## what it does

- Four reminder categories: **Posture**, **Stretch**, **Movement**, **Water**
- Live countdown, pause/resume, and a "remind now" action
- A separate interval for each category, 1 to 240 minutes, changed in
  5-minute steps right on its card
- Snooze for 5, 10, 15 or 20 minutes
- Random messages that avoid repeating the previous one
- Custom messages in `messages.json`, reloadable without a restart
- Wall-clock deadlines: a reminder missed during sleep fires on wake
- One always-on-top 420 × 232 reminder window, created on demand and destroyed
  on dismiss
- A tray icon on Windows and macOS: close the dashboard to hide it, then use
  **Show Stretching**, **Pause / resume reminders**, **Remind me now** or
  **Quit** from the tray. On Linux the tray uses StatusNotifierItem where the
  desktop supports it; closing the window still quits there.
- Single instance via an advisory lock
- Local only: no accounts, telemetry, ads or network calls

The reminder categories, message library and JSON settings schema are shared
with the GPUI version.

## low resource by design

- **Paused:** no repaint requests at all. Measured 0 CPU ticks over 10 seconds.
- **Counting down, focused:** one repaint per second, and only the countdown
  needs it.
- **Counting down, unfocused:** one repaint every five seconds.
- **Minimized:** wakes exactly at the next deadline instead of rendering.
- **Reminder open:** the countdown task is stopped and the static popup requests
  no repaints. Measured 0 CPU ticks over 10 seconds.
- No idle animations, no polling thread, no hidden timer churn.

On the headless test machine, using Mesa's software Vulkan (lavapipe), the
release build used about **2% of one CPU core** while actively showing a
one-second countdown, and **0% while paused or showing a reminder**. On real
hardware the GPU does the drawing and CPU use is lower still. Release RSS was
about 130 MB with the reminder open.

## build

The app uses wgpu's Vulkan backend on Linux, so a working Vulkan driver is
required:

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  libx11-dev libxkbcommon-x11-dev libvulkan-dev mesa-vulkan-drivers
```

Then:

```sh
cargo run --release
```

A debug build also works:

```sh
cargo run
```

The bundled [Inter](https://rsms.me/inter/) and
[Instrument Serif](https://github.com/Instrument/instrument-serif) fonts are
under the SIL Open Font License. The icons are drawn in code, so there are no
image assets to load.

## using it

| action | how |
| --- | --- |
| pause / resume | click **Pause**, or press `space` |
| show a reminder now | click **Now**, or press `r` |
| dismiss a reminder | **Done**, `esc`, `enter` or `space` |
| snooze a reminder | **Snooze**, or press `s` |
| change a category interval | `-` / `+` on that category's card |
| hide the dashboard | close the window (Windows/macOS) |
| quit | **Quit** in the tray menu (Windows/macOS) |
| edit messages | edit `messages.json`, then **Reload messages** |

Closing the dashboard quits the app.

## files

Settings and messages are shared with the GPUI version:

- **Linux:** `$XDG_DATA_HOME/stretching` or `~/.local/share/stretching`
- **macOS:** `~/Library/Application Support/Stretching`
- **Windows:** `%LOCALAPPDATA%\Stretching`

`STRETCHING_DATA_DIR` overrides the location, which is useful for testing.

`settings.json`:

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
will not be scheduled:

```json
{
  "movement": ["a custom nudge", "another one"],
  "posture": ["sit like you mean it"],
  "stretch": ["reach for the ceiling"],
  "water": ["sip sip"]
}
```

## differences from the original and the GPUI version

- The dashboard is a normal window; on Windows/macOS closing it hides it to the
  tray instead of quitting. On Linux closing quits (the tray icon is shown only
  where the desktop supports StatusNotifierItem).
- The reminder is a borderless, always-on-top egui viewport rather than a native
  notification window.
- Settings save immediately; there is no separate Save/Cancel dialog.
- Lock-screen awareness is not implemented cross-platform. Sleep is handled by
  the wall-clock deadline.
- Single-instance startup exits quietly.

## license

MIT. The original application and its message library are
Copyright (c) 2026 loving5. See [LICENSE](LICENSE).
