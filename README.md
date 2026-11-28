# Stretching

Stretching is a small Windows tray app that reminds you to take care of yourself while you're at your desk. It gives you occasional reminders to fix your posture, stretch, get up and move, or drink some water.

It runs quietly in the system tray with no main window, internet connection, or background service. Set your interval, choose which reminders you want, and leave it running.


<img width="362" height="143" alt="image" src="https://github.com/user-attachments/assets/0debcb07-9fac-44dc-a0c5-f4adb83dc5c0" />

<img width="342" height="332" alt="image" src="https://github.com/user-attachments/assets/d464027b-f6e7-4043-a95f-4c88e222fb3b" />

**v1.0.0** · Windows 11 x64 · MIT License

## Features

- Reminders for **Posture**, **Stretch**, **Movement**, and **Water**.
- Adjustable reminder interval from **1 to 240 minutes** (default: 30).
- **Snooze** for 5, 10, 15, or 20 minutes (default: 5).
- Pause and resume reminders whenever you want.
- Custom reminder messages.
- Pauses automatically when Windows is locked or asleep.
- No installer, .NET installation, admin rights, account, internet connection, or telemetry.
- Only one instance runs at a time.

## Requirements

- 64-bit Windows. Windows 11 is tested; Windows 10 22H2 is best-effort.
- No .NET installation or administrator rights required.

## Download and run

1. Download `Stretching-v1.0.0-win-x64.zip` from the [Releases page](https://github.com/loving5/stretching/releases).
2. Extract the ZIP somewhere convenient. Don't run it from inside the ZIP preview.
3. Run `Stretching.exe`.
4. If the tray icon is hidden, click the `^` chevron and drag the icon onto the taskbar to keep it visible.

Windows may show a SmartScreen warning because the app isn't signed. If you downloaded it from the official Releases page, choose **More info → Run anyway**.

## Using Stretching

Right-click the tray icon to open the menu:

- **Pause reminders / Resume reminders** — stop or restart reminders. Pausing also closes an open reminder.
- **Settings...** — adjust the interval, snooze time, and reminder categories.
- **Exit** — quit the app. Closing a window won't quit it.

### Reminders

Reminders appear in the bottom-right corner of the monitor your mouse is on, and stay on top of other windows. Each popup contains a category and a message.

- **Done**, **Enter**, **Escape**, or **X** closes the popup and starts the next regular reminder interval.
- **Snooze N min** postpones the reminder by your chosen amount.
- Only one reminder popup can be open at a time.

Windows sleep and lock are handled automatically. Reminders pause while the computer is asleep or locked, and a fresh interval starts when you return.

### Settings

- **Interval:** 1–240 minutes (default: 30).
- **Snooze:** 5, 10, 15, or 20 minutes (default: 5).
- **Categories:** Posture, Stretch, Movement, and Water. At least one must be enabled.

Click **Save** to apply changes. **Cancel**, **Escape**, or **X** closes Settings without saving. Changing the interval resets the pending regular reminder timer, but won't affect a popup that's already open.

## Custom messages

You can edit the reminder messages in:

`%LOCALAPPDATA%\Stretching\messages.json`

The file is created on first launch with 25 messages per category and isn't overwritten afterward. Open it in Notepad, make your changes, save it as UTF-8, and restart Stretching.

The file is a JSON object with four arrays: `posture`, `stretch`, `movement`, and `water`.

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

Add, edit, or remove messages as you like, but keep the JSON valid. Use double quotes, separate items with commas, don't add comments, and don't leave trailing commas.

- A missing category uses its built-in default messages.
- An empty array (`[]`) disables that category, even if it's enabled in Settings.
- Invalid entries are skipped.
- If the file is malformed, Stretching falls back to the built-in messages and leaves your file untouched.
- If all enabled categories have no messages, the popup displays **No reminder messages are available.**

Delete an individual category to restore its built-in messages, or delete the whole file to restore all defaults. Changes take effect after restarting the app.

Apostrophes written as `\u0027` are normal JSON escaping.

## Files, privacy, and uninstall

- **Settings:** `%LOCALAPPDATA%\Stretching\settings.json` (created the first time you save Settings).
- **Messages:** `%LOCALAPPDATA%\Stretching\messages.json`.
- No network requests, accounts, telemetry, ads, cloud services, or database.
- Settings and messages are stored as plain local JSON files and aren't encrypted.

To uninstall, choose **Exit** from the tray menu and delete the extracted app folder. If you want to remove your saved settings and messages too, delete `%LOCALAPPDATA%\Stretching` and `%TEMP%\.net\Stretching`.

## Troubleshooting

- **SmartScreen / unknown publisher:** expected for an unsigned app. Choose **More info → Run anyway** only if you downloaded it from the official Releases page.
- **Tray icon missing:** check the `^` overflow area and Task Manager for `Stretching.exe`.
- **"Stretching is already running":** find and use the existing tray icon.
- **No reminders:** check whether reminders are paused, your interval, which monitor your mouse is on, and whether your message arrays are empty.
- **Custom messages aren't loading:** restart the app and check the file path, JSON formatting, category names, and Settings checkboxes.
- **Settings won't save:** make sure `%LOCALAPPDATA%\Stretching` exists and is writable.
- **Can't quit:** choose **Exit** from the tray menu.

## Verify download

To check the ZIP's SHA256 hash:

```powershell
Get-FileHash .\Stretching-v1.0.0-win-x64.zip -Algorithm SHA256
```

Compare the result with the `.sha256` file or the hash listed on the Releases page.

## Build from source

Requires the .NET 10 SDK.

```powershell
dotnet build Stretching.sln
dotnet run --project src/Stretching
```

Build output: `src\Stretching\bin\Debug\net10.0-windows\`.

See [TESTING.md](TESTING.md) for testing details.

## License

MIT. See [LICENSE](LICENSE).
