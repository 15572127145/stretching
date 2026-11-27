using System.ComponentModel;
using System.Drawing;
using System.Windows.Forms;
using Microsoft.Win32;

namespace Stretching;

internal sealed class TrayAppContext : ApplicationContext
{
    private const int ReminderIntervalMilliseconds = 10_000;
    private const int SnoozeIntervalMilliseconds = 5 * 60 * 1000;

    private readonly NotifyIcon _notifyIcon;
    private readonly ContextMenuStrip _menu;
    private readonly Icon _icon;
    private readonly ReminderForm _reminderForm;
    private readonly System.Windows.Forms.Timer _reminderTimer;
    private readonly ToolStripMenuItem _pauseItem;

    private bool _isPaused;
    private volatile bool _isSuspended;
    private volatile bool _isLocked;
    private int _nextReminderDelayMilliseconds = ReminderIntervalMilliseconds;
    private volatile bool _disposed;

    public TrayAppContext()
    {
        _icon = (Icon)SystemIcons.Application.Clone();

        _reminderForm = new ReminderForm();
        _reminderForm.Dismissed += OnReminderDismissed;
        _reminderForm.SnoozeRequested += OnReminderSnoozeRequested;

        // Create the form's handle now so system-event callbacks can be
        // marshaled to the UI thread even before the first popup is shown.
        _ = _reminderForm.Handle;

        _pauseItem = new ToolStripMenuItem("Pause reminders");
        _pauseItem.Click += (_, _) => TogglePause();

        var settingsItem = new ToolStripMenuItem("Settings...")
        {
            Enabled = false
        };

        var exitItem = new ToolStripMenuItem("Exit");
        exitItem.Click += (_, _) => ExitApplication();

        _menu = new ContextMenuStrip();
        _menu.Items.Add(_pauseItem);
        _menu.Items.Add(settingsItem);
        _menu.Items.Add(new ToolStripSeparator());
        _menu.Items.Add(exitItem);

        _notifyIcon = new NotifyIcon
        {
            Icon = _icon,
            Text = "Stretching",
            Visible = true,
            ContextMenuStrip = _menu
        };

        _reminderTimer = new System.Windows.Forms.Timer();
        _reminderTimer.Tick += OnReminderTimerTick;

        SystemEvents.PowerModeChanged += OnPowerModeChanged;
        SystemEvents.SessionSwitch += OnSessionSwitch;

        ScheduleReminder(ReminderIntervalMilliseconds);
    }

    private void TogglePause()
    {
        _isPaused = !_isPaused;
        _pauseItem.Text = _isPaused ? "Resume reminders" : "Pause reminders";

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

    private void ScheduleReminder(int delayMilliseconds)
    {
        _nextReminderDelayMilliseconds = delayMilliseconds;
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

        _nextReminderDelayMilliseconds = ReminderIntervalMilliseconds;
        _reminderForm.ShowReminder();
    }

    private void OnReminderDismissed(object? sender, EventArgs e)
    {
        ScheduleReminder(ReminderIntervalMilliseconds);
    }

    private void OnReminderSnoozeRequested(object? sender, EventArgs e)
    {
        ScheduleReminder(SnoozeIntervalMilliseconds);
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

            _notifyIcon.Visible = false;
            _notifyIcon.Dispose();
            _menu.Dispose();
            _icon.Dispose();
        }

        base.Dispose(disposing);
    }
}
