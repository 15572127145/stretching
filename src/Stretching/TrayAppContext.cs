using System.Drawing;
using System.Windows.Forms;

namespace Stretching;

internal sealed class TrayAppContext : ApplicationContext
{
    private const int ReminderIntervalMilliseconds = 10_000;

    private readonly NotifyIcon _notifyIcon;
    private readonly ContextMenuStrip _menu;
    private readonly Icon _icon;
    private readonly ReminderForm _reminderForm;
    private readonly System.Windows.Forms.Timer _reminderTimer;
    private bool _disposed;

    public TrayAppContext()
    {
        _icon = (Icon)SystemIcons.Application.Clone();

        _reminderForm = new ReminderForm();
        _reminderForm.Dismissed += OnReminderDismissed;

        var pauseItem = new ToolStripMenuItem("Pause reminders")
        {
            Enabled = false
        };

        var settingsItem = new ToolStripMenuItem("Settings...")
        {
            Enabled = false
        };

        var exitItem = new ToolStripMenuItem("Exit");
        exitItem.Click += (_, _) => ExitApplication();

        _menu = new ContextMenuStrip();
        _menu.Items.Add(pauseItem);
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

        _reminderTimer = new System.Windows.Forms.Timer
        {
            Interval = ReminderIntervalMilliseconds
        };
        _reminderTimer.Tick += OnReminderTimerTick;
        _reminderTimer.Start();
    }

    private void OnReminderTimerTick(object? sender, EventArgs e)
    {
        _reminderTimer.Stop();

        if (_reminderForm.Visible)
        {
            return;
        }

        _reminderForm.ShowReminder();
    }

    private void OnReminderDismissed(object? sender, EventArgs e)
    {
        _reminderTimer.Start();
    }

    private void ExitApplication()
    {
        _notifyIcon.Visible = false;
        ExitThread();
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing && !_disposed)
        {
            _disposed = true;

            _reminderTimer.Stop();
            _reminderTimer.Tick -= OnReminderTimerTick;
            _reminderTimer.Dispose();

            _reminderForm.Dismissed -= OnReminderDismissed;
            _reminderForm.Dispose();

            _notifyIcon.Visible = false;
            _notifyIcon.Dispose();
            _menu.Dispose();
            _icon.Dispose();
        }

        base.Dispose(disposing);
    }
}
