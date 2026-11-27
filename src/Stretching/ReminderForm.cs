using System.Drawing;
using System.Windows.Forms;

namespace Stretching;

internal sealed class ReminderForm : Form
{
    public ReminderForm()
    {
        Text = "Stretching";
        FormBorderStyle = FormBorderStyle.FixedToolWindow;
        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = false;
        ShowIcon = false;
        TopMost = true;
        MinimizeBox = false;
        MaximizeBox = false;
        AutoScaleMode = AutoScaleMode.Font;
        ClientSize = new Size(360, 150);

        var messageLabel = new Label
        {
            Text = "Time for a quick break.\r\n\r\nCheck your posture, stretch, or stand up for a moment.",
            Dock = DockStyle.Fill,
            TextAlign = ContentAlignment.MiddleLeft,
            Padding = new Padding(16, 12, 16, 0)
        };

        var doneButton = new Button
        {
            Text = "Done",
            AutoSize = true
        };
        doneButton.Click += (_, _) => Dismiss();

        var snoozeButton = new Button
        {
            Text = "Snooze 5 min",
            AutoSize = true
        };
        snoozeButton.Click += (_, _) => Snooze();

        var buttonPanel = new FlowLayoutPanel
        {
            FlowDirection = FlowDirection.RightToLeft,
            Dock = DockStyle.Bottom,
            AutoSize = true,
            Padding = new Padding(16, 8, 16, 16)
        };
        buttonPanel.Controls.Add(doneButton);
        buttonPanel.Controls.Add(snoozeButton);

        Controls.Add(messageLabel);
        Controls.Add(buttonPanel);

        AcceptButton = doneButton;
        KeyPreview = true;
        KeyDown += (_, e) =>
        {
            if (e.KeyCode == Keys.Escape)
            {
                Dismiss();
            }
        };
        FormClosing += OnFormClosing;
    }

    public event EventHandler? Dismissed;
    public event EventHandler? SnoozeRequested;

    public void ShowReminder()
    {
        PositionBottomRight();
        Show();
        Activate();
    }

    private void PositionBottomRight()
    {
        var workingArea = Screen.PrimaryScreen?.WorkingArea ?? Screen.GetWorkingArea(this);
        Location = new Point(
            workingArea.Right - Width - 16,
            workingArea.Bottom - Height - 16);
    }

    private void Dismiss()
    {
        if (!Visible)
        {
            return;
        }

        Hide();
        Dismissed?.Invoke(this, EventArgs.Empty);
    }

    private void Snooze()
    {
        if (!Visible)
        {
            return;
        }

        Hide();
        SnoozeRequested?.Invoke(this, EventArgs.Empty);
    }

    private void OnFormClosing(object? sender, FormClosingEventArgs e)
    {
        if (e.CloseReason == CloseReason.UserClosing)
        {
            e.Cancel = true;
            Dismiss();
        }
    }
}
