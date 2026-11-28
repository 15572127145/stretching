# Stretching

A small, lightweight Windows tray app that reminds you to correct your posture, stretch, move, and drink water.

## Features

- Lives in the Windows notification area; there is no main window.
- Shows a reminder popup at your chosen interval.
- Each reminder shows one short message from a randomly selected enabled category, with the category name as a heading.
- **Done**, **Escape**, **Enter**, and the window **X** dismiss the popup.
- **Snooze 5 min** postpones the next reminder for five minutes.
- **Pause reminders** stops reminders until you resume.
- Settings are saved locally as JSON.
- Only one instance runs at a time.

## Requirements

- Windows 11 (developed and tested there).
- Windows 10 22H2 is best-effort and has not been formally tested.
- Building from source requires the .NET 10 SDK.

A packaged release is not available yet. Build from source using the instructions below.

## Usage

1. Start the app. It appears in the notification area; Windows may place it in the overflow flyout, where you can pin it.
2. Right-click the tray icon to:
   - **Pause reminders** / **Resume reminders**
   - **Settings...**
   - **Exit**
3. When a reminder appears:
   - Read the message.
   - Click **Done** to dismiss it.
   - Click **Snooze 5 min** to postpone it.
   - Press **Escape** or the window **X** to dismiss it.
4. Choose **Exit** from the tray menu to quit the app completely.

## Settings

Open **Settings...** from the tray menu.

- **Reminder interval:** 1–240 minutes. The default is 30 minutes.
- **Categories:** Posture, Stretch, Movement, and Water. At least one must remain enabled.
- Each reminder randomly picks one enabled category and shows a message from it.
- **Save** applies the settings and closes the window.
- **Cancel**, **Escape**, or the window **X** closes the window without saving.
- A pending normal wait restarts with the new interval. A pending Snooze keeps its five-minute delay, and a popup that is already open is not rebuilt.

Settings are stored at:

```text
%LOCALAPPDATA%\Stretching\settings.json
```

If the file is missing, corrupt, or contains invalid values, the app falls back to safe defaults instead of failing to start. Save settings again to overwrite a bad file. To reset to defaults, exit the app, delete the file, and start it again.

## Privacy

- No accounts, cloud, telemetry, ads, or internet functionality.
- No network requests are made.
- Settings are stored only on this PC as plain local JSON.
- Reminder messages are built into the app; nothing is fetched.

## Limitations

- Snooze is fixed at five minutes.
- Reminder messages are chosen randomly from the enabled categories; message history is not saved.
- Consecutive category repeats are avoided when more than one category is enabled.
- Category rotation, per-category intervals, and custom message editing are not implemented.
- No auto-start with Windows yet.
- No installer, auto-update, or code signing yet.
- The reminder popup is topmost and can take focus.
- Only one instance can run; launching a second copy shows a message and exits.
- Closing the Settings window hides it rather than quitting the app.

## Build from source

```powershell
cd D:\dev\projects\stretching
dotnet build Stretching.sln
dotnet run --project src/Stretching
```

If `dotnet` is not on your PATH, use the full path to the SDK:

```powershell
& "C:\Program Files\dotnet\dotnet.exe" build Stretching.sln
```

Build output goes to `src\Stretching\bin\Debug\net10.0-windows\`.

## Testing

See [TESTING.md](TESTING.md) for the manual test checklist, including DPI, accessibility, multi-monitor, and resource-leak checks.

## License

MIT. See [LICENSE](LICENSE).
