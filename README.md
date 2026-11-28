# Stretching

A small, lightweight Windows tray app that reminds you to correct your posture, stretch, move, and drink water.

## Download and run

1. Download `Stretching-v1.0.0-win-x64.zip` from the GitHub **Releases** page.
2. Extract the ZIP anywhere you like.
3. Run `Stretching.exe`.

No installer is required. No .NET installation is required. No administrator rights are required. The app is portable: stop it, then delete the extracted folder to remove the program.

## Requirements

- Windows 11 (recommended; developed and tested there).
- Windows 10 22H2 is best-effort and has not been formally tested.
- 64-bit Windows (x64).

## Usage

1. Start `Stretching.exe`. The app appears in the notification area; it has no main window.
2. If you do not see the icon, click the `^` chevron in the taskbar to open the overflow flyout, then drag the icon onto the taskbar to pin it.
3. Right-click the tray icon to use:
   - **Pause reminders** / **Resume reminders**
   - **Settings...**
   - **Exit**
4. When a reminder appears:
   - Read the message.
   - Click **Done** to dismiss it.
   - Click **Snooze** to postpone it for your configured duration.
   - Press **Escape** or the window **X** to dismiss it.
5. Choose **Exit** from the tray menu to quit the app completely.

Only one copy can run at a time. Launching a second copy shows a message and exits.

## Settings

Open **Settings...** from the tray menu.

- **Reminder interval:** 1–240 minutes. The default is 30 minutes.
- **Snooze duration:** 5, 10, 15, or 20 minutes. The default is 5 minutes.
- **Categories:** Posture, Stretch, Movement, and Water. At least one must remain enabled.
- Each reminder randomly picks one enabled category and shows one message from it.
- **Save** applies the settings and closes the window.
- **Cancel**, **Escape**, or the window **X** closes the window without saving.

Settings are stored at:

```text
%LOCALAPPDATA%\Stretching\settings.json
```

If the file is missing, corrupt, or contains invalid values, the app falls back to safe defaults instead of failing to start. To reset to defaults, exit the app, delete the file, and start it again.

## Custom reminder messages

Reminder messages are stored at:

```text
%LOCALAPPDATA%\Stretching\messages.json
```

The file is created on first launch with the built-in messages and is never overwritten on later launches or app updates. It contains four arrays named `posture`, `stretch`, `movement`, and `water`. Edit the text and restart the app to use your changes.

- An empty array disables that category for reminders, even if the category is still enabled in Settings.
- A missing category uses the built-in default messages for that category.
- Invalid entries are skipped.
- If the whole file is malformed or unreadable, the app uses the built-in defaults and leaves your file untouched.

## Privacy

- No accounts, cloud, telemetry, ads, or internet functionality.
- No network requests are made.
- Settings are stored only on this PC as plain local JSON.
- Reminder messages are stored in a local JSON file; nothing is fetched.

## Uninstall

1. Choose **Exit** from the tray menu.
2. Delete the extracted `Stretching-v1.0.0-win-x64` folder.
3. Optionally, delete `%LOCALAPPDATA%\Stretching` to remove your saved settings and custom messages.

## Limitations

- The app is unsigned, so Windows SmartScreen may warn about an unknown publisher on first launch. Choose **More info** → **Run anyway** if you are comfortable with the download.
- Windows Defender may take a moment to scan the app the first time it runs.
- Snooze is configurable at 5, 10, 15, or 20 minutes.
- Reminder messages are chosen randomly from the enabled categories; message history is not saved.
- Consecutive category repeats are avoided when more than one category is enabled.
- A category with an empty messages array is excluded from reminders.
- Category rotation and per-category intervals are not implemented.
- No auto-start with Windows yet.
- No installer, auto-update, or code signing yet.
- The reminder popup is topmost and can take focus.
- Closing the Settings window hides it rather than quitting the app.

## Verifying your download

Each release includes a SHA256 checksum file next to the ZIP. On Windows PowerShell you can run:

```powershell
Get-FileHash .\Stretching-v1.0.0-win-x64.zip -Algorithm SHA256
```

Compare the result with the hash shown on the release page.

## For developers: build from source

Building from source requires the .NET 10 SDK.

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

See [TESTING.md](TESTING.md) for the manual test checklist.

## License

MIT. See [LICENSE](LICENSE).
