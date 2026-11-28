# Stretching

Stretching is a lightweight, non-obtrusive Windows tray app that reminds you to check your posture, stretch, move, and drink water. It runs quietly in the notification area, has no main window, and makes no network requests. It is built to stay out of your way: one timer, no polling loop, and no background service.

**v1.0.0** · Windows 11 x64 (tested) · MIT License

## Features

- Four categories: **Posture**, **Stretch**, **Movement**, and **Water**.
- A reminder every **1–240 minutes** (default: 30).
- **Snooze** for 5, 10, 15, or 20 minutes (default: 5).
- Pause/resume, custom messages, and sleep/lock awareness.
- No installer, .NET install, administrator rights, accounts, telemetry, or internet.
- Only one copy can run at a time.

## Requirements

- 64-bit Windows. Windows 11 is tested; Windows 10 22H2 is best-effort.
- No .NET installation or administrator rights needed.

## Download and run

1. Download `Stretching-v1.0.0-win-x64.zip` from the [Releases page](https://github.com/loving5/stretching/releases).
2. Extract the ZIP. Do not run the app from inside the ZIP preview.
3. Run `Stretching.exe`.
4. If the tray icon is hidden, click the **`^`** chevron and drag it onto the taskbar.

The first launch may show a SmartScreen warning because the app is unsigned. Choose **More info → Run anyway**, but only for an official download.

## Using Stretching

Right-click the tray icon:

- **Pause reminders / Resume reminders** — stops or restarts the timer and hides an open popup.
- **Settings...** — change the interval, Snooze time, and categories.
- **Exit** — quits the app. Closing windows does not quit it.

**Reminders:** the popup appears bottom-right on the monitor containing the mouse and stays on top. It shows a category and one message. **Done**, **Enter**, **Escape**, or **X** dismisses it and schedules the next normal reminder. **Snooze N min** postpones it. Only one popup can be open at a time. Sleep or lock pauses reminders, and a fresh wait starts after you return.

**Settings:** interval 1–240 minutes (default 30); Snooze 5, 10, 15, or 20 minutes (default 5); at least one category must stay enabled. **Save** applies; **Cancel**, **Escape**, or **X** discards. Changing the interval restarts a pending normal wait; a visible popup is unchanged.

## Custom messages

Edit `%LOCALAPPDATA%\Stretching\messages.json`. It is created on first launch with 25 messages per category and never overwritten. Use Notepad, save as UTF-8, and restart the app.

The file is a JSON object with arrays named `posture`, `stretch`, `movement`, and `water`:

```json
{
  "posture": [
    "Sit back and let the chair support you.",
    "Drop your shoulders and unclench your jaw."
  ],
  "stretch": [
    "Roll your shoulders back a few times."
  ],
  "movement": [
    "Take a short walk and come back refreshed."
  ],
  "water": [
    "Take a few sips of water."
  ]
}
```

Add, change, or remove messages freely, but keep the JSON valid: double quotes, commas between items, no comments, and no trailing comma.

- A missing category uses the built-in default messages.
- An empty array (`[]`) disables that category, even if it is enabled in Settings.
- Invalid entries are skipped.
- A malformed file falls back to the built-in messages and leaves your file unchanged.
- If every enabled category is empty, the popup says **No reminder messages are available.**

Delete a category to restore its built-ins; delete the file to restore all. Changes apply after restarting the app. Apostrophes written as `\u0027` are normal JSON escaping.

## Files, privacy, and uninstall

- **Settings:** `%LOCALAPPDATA%\Stretching\settings.json` (created on the first **Save**).
- **Messages:** `%LOCALAPPDATA%\Stretching\messages.json`.
- No network, accounts, telemetry, ads, cloud, or database. Files are plain local JSON and are not encrypted.
- **Uninstall:** choose **Exit**, delete the extracted app folder, and optionally delete `%LOCALAPPDATA%\Stretching` and `%TEMP%\.net\Stretching`.

## Troubleshooting

- **SmartScreen / unknown publisher:** expected for an unsigned app. Use **More info → Run anyway** only for an official download.
- **No tray icon:** check the `^` overflow area and Task Manager for `Stretching.exe`.
- **"Stretching is already running":** use the existing tray icon.
- **No reminders:** check Pause, the interval, the monitor with the mouse, and whether your message arrays are empty.
- **Custom messages ignored:** restart; check the file path, JSON, key names, and category checkboxes.
- **Settings won't save:** make sure `%LOCALAPPDATA%\Stretching` exists and is writable.
- **Can't quit:** use **Exit** from the tray menu.

## Limitations

- One global interval; no per-category intervals or category rotation.
- No reminder history; pause and pending Snooze are not saved across restarts.
- Reminders are silent and do not integrate with Focus Assist or full-screen apps. The popup can take focus.
- The Settings window is not topmost and has no taskbar button.
- No auto-update, code signing, or start-with-Windows option.
- Windows 10, high DPI, high contrast, and screen readers are not formally tested.

## Verify download

```powershell
Get-FileHash .\Stretching-v1.0.0-win-x64.zip -Algorithm SHA256
```

Compare with the `.sha256` file or the hash on the Releases page.

## Build from source

Requires the .NET 10 SDK:

```powershell
dotnet build Stretching.sln
dotnet run --project src/Stretching
```

Build output: `src\Stretching\bin\Debug\net10.0-windows\`. See [TESTING.md](TESTING.md).

## License

MIT. See [LICENSE](LICENSE).