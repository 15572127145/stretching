using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Stretching;

internal sealed class TrayAppContext : ApplicationContext
{
    private const int MillisecondsPerMinute = 60_000;

    private readonly NotifyIcon _notifyIcon;
    private readonly ContextMenuStrip _menu;
    private readonly Icon _icon;
    private readonly ReminderForm _reminderForm;
    private readonly System.Windows.Forms.Timer _reminderTimer;
    private readonly ToolStripMenuItem _pauseItem;

    private AppSettings _settings;
    private SettingsForm? _settingsForm;
    private bool _isPaused;
    private volatile bool _isSuspended;
    private volatile bool _isLocked;
    private int _nextReminderDelayMilliseconds;
    private bool _isSnoozePending;
    private ReminderCategory? _previousCategory;
    private string? _previousMessage;
    private volatile bool _disposed;

    public TrayAppContext()
    {
        _settings = AppSettings.Load();
        MessageLibrary.Load();

        _icon = LoadAppIcon();

        _reminderForm = new ReminderForm();
        _reminderForm.Dismissed += OnReminderDismissed;
        _reminderForm.SnoozeRequested += OnReminderSnoozeRequested;

        // Create the form's handle now so system-event callbacks can be
        // marshaled to the UI thread even before the first popup is shown.
        _ = _reminderForm.Handle;

        _pauseItem = new ToolStripMenuItem("&Pause reminders");
        _pauseItem.Click += (_, _) => TogglePause();

        var settingsItem = new ToolStripMenuItem("&Settings...");
        settingsItem.Click += (_, _) => ShowSettings();

        var exitItem = new ToolStripMenuItem("E&xit");
        exitItem.Click += (_, _) => ExitApplication();

        _menu = new ContextMenuStrip();
        _menu.Items.Add(_pauseItem);
        _menu.Items.Add(settingsItem);
        _menu.Items.Add(new ToolStripSeparator());
        _menu.Items.Add(exitItem);

        _notifyIcon = new NotifyIcon
        {
            Icon = _icon,
            Text = "Stretching - break reminders",
            Visible = true,
            ContextMenuStrip = _menu
        };

        _reminderTimer = new System.Windows.Forms.Timer();
        _reminderTimer.Tick += OnReminderTimerTick;

        SystemEvents.PowerModeChanged += OnPowerModeChanged;
        SystemEvents.SessionSwitch += OnSessionSwitch;

        ScheduleReminder(NormalReminderDelayMilliseconds, isSnooze: false);
    }

    private int NormalReminderDelayMilliseconds =>
        _settings.ReminderIntervalMinutes * MillisecondsPerMinute;

    private int SnoozeIntervalMilliseconds =>
        _settings.SnoozeMinutes * MillisecondsPerMinute;

    private static Icon LoadAppIcon()
    {
        using Stream? stream = typeof(TrayAppContext).Assembly
            .GetManifestResourceStream("Stretching.AppIcon.ico");

        return stream is null
            ? (Icon)SystemIcons.Application.Clone()
            : new Icon(stream, SystemInformation.SmallIconSize);
    }

    private void UpdateTrayText()
    {
        _notifyIcon.Text = _isPaused
            ? "Stretching - reminders paused"
            : "Stretching - break reminders";
    }

    private void ShowSettings()
    {
        if (_settingsForm is null)
        {
            _settingsForm = new SettingsForm();
            _settingsForm.SaveRequested += OnSettingsSaveRequested;
        }

        if (!_settingsForm.Visible)
        {
            _settingsForm.LoadSettings(_settings);
            _settingsForm.Show();
        }

        _settingsForm.Activate();
    }

    private void OnSettingsSaveRequested(object? sender, EventArgs e)
    {
        if (_settingsForm is null)
        {
            return;
        }

        AppSettings candidate = _settingsForm.BuildSettings();

        if (!candidate.HasAtLeastOneCategoryEnabled())
        {
            MessageBox.Show(
                _settingsForm,
                "Enable at least one reminder category.",
                "Stretching",
                MessageBoxButtons.OK,
                MessageBoxIcon.Information);
            return;
        }

        if (!candidate.TrySave())
        {
            MessageBox.Show(
                _settingsForm,
                "Settings could not be saved. Check that the folder is writable and try again.",
                "Stretching",
                MessageBoxButtons.OK,
                MessageBoxIcon.Warning);
            return;
        }

        bool intervalChanged =
            candidate.ReminderIntervalMinutes != _settings.ReminderIntervalMinutes;

        _settings = candidate;
        _settingsForm.Hide();

        if (intervalChanged && !_isSnoozePending)
        {
            ScheduleReminder(NormalReminderDelayMilliseconds, isSnooze: false);
        }
    }

    private void TogglePause()
    {
        _isPaused = !_isPaused;
        _pauseItem.Text = _isPaused ? "&Resume reminders" : "&Pause reminders";
        UpdateTrayText();

        if (_isPaused)
        {
            _reminderTimer.Stop();
            _reminderForm.Hide();
        }
        else
        {
            StartTimerIfAllowed();
        }
    }

    private void ScheduleReminder(int delayMilliseconds, bool isSnooze)
    {
        _nextReminderDelayMilliseconds = delayMilliseconds;
        _isSnoozePending = isSnooze;
        StartTimerIfAllowed();
    }

    private void StartTimerIfAllowed()
    {
        if (_isPaused || _isSuspended || _isLocked || _reminderForm.Visible)
        {
            return;
        }

        _reminderTimer.Stop();
        _reminderTimer.Interval = _nextReminderDelayMilliseconds;
        _reminderTimer.Start();
    }

    private void OnReminderTimerTick(object? sender, EventArgs e)
    {
        _reminderTimer.Stop();

        if (_isPaused || _isSuspended || _isLocked || _reminderForm.Visible)
        {
            return;
        }

        _nextReminderDelayMilliseconds = NormalReminderDelayMilliseconds;
        _isSnoozePending = false;
        ShowNextReminder();
    }

    private void ShowNextReminder()
    {
        List<ReminderCategory> enabledCategories = GetEnabledCategories();

        if (enabledCategories.Count == 0)
        {
            _previousCategory = null;
            _previousMessage = null;
            _reminderForm.ShowReminder(
                ReminderMessages.FallbackCategoryName,
                ReminderMessages.FallbackMessage,
                _settings.SnoozeMinutes);
            return;
        }

        ReminderCategory category;

        if (enabledCategories.Count == 1)
        {
            category = enabledCategories[0];
        }
        else
        {
            var categoryCandidates = new List<ReminderCategory>(enabledCategories);
            if (_previousCategory is ReminderCategory previousCategory)
            {
                categoryCandidates.Remove(previousCategory);
            }

            category = categoryCandidates[Random.Shared.Next(categoryCandidates.Count)];
        }

        string[] messages = MessageLibrary.GetMessages(category);
        string message;

        if (messages.Length == 0)
        {
            message = ReminderMessages.FallbackMessage;
        }
        else
        {
            var messageCandidates = new List<string>(messages);
            if (messageCandidates.Count > 1 && _previousMessage is not null)
            {
                messageCandidates.Remove(_previousMessage);
            }

            message = messageCandidates[Random.Shared.Next(messageCandidates.Count)];
        }

        if (string.IsNullOrEmpty(message))
        {
            message = ReminderMessages.FallbackMessage;
        }

        _previousCategory = category;
        _previousMessage = message;
        _reminderForm.ShowReminder(
            ReminderMessages.GetCategoryName(category),
            message,
            _settings.SnoozeMinutes);
    }

    private List<ReminderCategory> GetEnabledCategories()
    {
        var categories = new List<ReminderCategory>(4);

        if (_settings.PostureEnabled && MessageLibrary.GetMessages(ReminderCategory.Posture).Length > 0)
        {
            categories.Add(ReminderCategory.Posture);
        }

        if (_settings.StretchEnabled && MessageLibrary.GetMessages(ReminderCategory.Stretch).Length > 0)
        {
            categories.Add(ReminderCategory.Stretch);
        }

        if (_settings.MovementEnabled && MessageLibrary.GetMessages(ReminderCategory.Movement).Length > 0)
        {
            categories.Add(ReminderCategory.Movement);
        }

        if (_settings.WaterEnabled && MessageLibrary.GetMessages(ReminderCategory.Water).Length > 0)
        {
            categories.Add(ReminderCategory.Water);
        }

        return categories;
    }

    private void OnReminderDismissed(object? sender, EventArgs e)
    {
        ScheduleReminder(NormalReminderDelayMilliseconds, isSnooze: false);
    }

    private void OnReminderSnoozeRequested(object? sender, EventArgs e)
    {
        ScheduleReminder(SnoozeIntervalMilliseconds, isSnooze: true);
    }

    private void OnPowerModeChanged(object? sender, PowerModeChangedEventArgs e)
    {
        if (e.Mode == PowerModes.Suspend)
        {
            // Set this before marshaling so a queued timer tick cannot show
            // a stale popup while the UI thread is handling the event.
            _isSuspended = true;
            PostToUi(HandleSuspend);
        }
        else if (e.Mode == PowerModes.Resume)
        {
            PostToUi(HandleResume);
        }
    }

    private void OnSessionSwitch(object? sender, SessionSwitchEventArgs e)
    {
        if (e.Reason == SessionSwitchReason.SessionLock)
        {
            // Set this before marshaling so a queued timer tick cannot show
            // a stale popup while the UI thread is handling the event.
            _isLocked = true;
            PostToUi(HandleLock);
        }
        else if (e.Reason == SessionSwitchReason.SessionUnlock)
        {
            PostToUi(HandleUnlock);
        }
    }

    private void HandleSuspend()
    {
        _isSuspended = true;
        StopReminderAndHidePopup();
    }

    private void HandleResume()
    {
        _isSuspended = false;
        StopHideAndRestart();
    }

    private void HandleLock()
    {
        _isLocked = true;
        StopReminderAndHidePopup();
    }

    private void HandleUnlock()
    {
        _isLocked = false;
        StopHideAndRestart();
    }

    private void StopReminderAndHidePopup()
    {
        _reminderTimer.Stop();
        _reminderForm.Hide();
    }

    private void StopHideAndRestart()
    {
        _reminderTimer.Stop();
        _reminderForm.Hide();
        StartTimerIfAllowed();
    }

    private void PostToUi(Action action)
    {
        if (_disposed || !_reminderForm.IsHandleCreated)
        {
            return;
        }

        try
        {
            _reminderForm.BeginInvoke(action);
        }
        catch (Exception ex) when (ex is InvalidOperationException or InvalidAsynchronousStateException)
        {
            // The window is shutting down; a late system event can be ignored.
        }
    }

    private void ExitApplication()
    {
        UnsubscribeFromSystemEvents();
        _reminderTimer.Stop();
        _reminderForm.Hide();
        _settingsForm?.Hide();
        _notifyIcon.Visible = false;
        ExitThread();
    }

    private void UnsubscribeFromSystemEvents()
    {
        SystemEvents.PowerModeChanged -= OnPowerModeChanged;
        SystemEvents.SessionSwitch -= OnSessionSwitch;
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing && !_disposed)
        {
            _disposed = true;

            UnsubscribeFromSystemEvents();

            _reminderTimer.Stop();
            _reminderTimer.Tick -= OnReminderTimerTick;
            _reminderTimer.Dispose();

            _reminderForm.Dismissed -= OnReminderDismissed;
            _reminderForm.SnoozeRequested -= OnReminderSnoozeRequested;
            _reminderForm.Dispose();

            if (_settingsForm is not null)
            {
                _settingsForm.SaveRequested -= OnSettingsSaveRequested;
                _settingsForm.Dispose();
            }

            _notifyIcon.Visible = false;
            _notifyIcon.Dispose();
            _menu.Dispose();
            _icon.Dispose();
        }

        base.Dispose(disposing);
    }
}
