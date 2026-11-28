using System.Drawing;
using System.Windows.Forms;

namespace Stretching;

internal sealed class ReminderForm : Form
{
    private readonly Font _categoryFont;
    private readonly Label _categoryLabel;
    private readonly Label _messageLabel;
    private readonly TableLayoutPanel _layout;
    private readonly Button _snoozeButton;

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
        AutoScaleDimensions = new SizeF(7F, 15F);
        AutoScaleMode = AutoScaleMode.Font;
        ClientSize = new Size(360, 180);

        _categoryFont = new Font(Font, FontStyle.Bold);

        _categoryLabel = new Label
        {
            AutoSize = true,
            Font = _categoryFont,
            TextAlign = ContentAlignment.MiddleLeft,
            Margin = new Padding(0, 0, 0, 6),
            UseMnemonic = false
        };

        _messageLabel = new Label
        {
            AutoSize = true,
            TextAlign = ContentAlignment.MiddleLeft,
            Margin = new Padding(0),
            UseMnemonic = false
        };

        var doneButton = new Button
        {
            Text = "&Done",
            AutoSize = true,
            TabIndex = 0
        };
        doneButton.Click += (_, _) => Dismiss();

        _snoozeButton = new Button
        {
            Text = "&Snooze 5 min",
            AutoSize = true,
            TabIndex = 1
        };
        _snoozeButton.Click += (_, _) => Snooze();

        var buttonPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.RightToLeft,
            Margin = new Padding(0, 12, 0, 0)
        };
        buttonPanel.Controls.Add(doneButton);
        buttonPanel.Controls.Add(_snoozeButton);

        _layout = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            ColumnCount = 1,
            RowCount = 3,
            Padding = new Padding(16)
        };
        _layout.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100F));
        _layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        _layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        _layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        _layout.Controls.Add(_categoryLabel, 0, 0);
        _layout.Controls.Add(_messageLabel, 0, 1);
        _layout.Controls.Add(buttonPanel, 0, 2);

        Controls.Add(_layout);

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

    public void ShowReminder(string categoryName, string message, int snoozeMinutes)
    {
        _categoryLabel.Text = categoryName;
        _snoozeButton.Text = $"&Snooze {snoozeMinutes} min";
        _messageLabel.MaximumSize = new Size(GetContentWidth(), 0);
        _messageLabel.Text = message;

        _layout.PerformLayout();
        int height = _layout.GetPreferredSize(new Size(ClientSize.Width, 0)).Height;
        ClientSize = new Size(ClientSize.Width, Math.Max(1, height));

        PositionBottomRight();
        Show();
        Activate();
    }

    private int GetContentWidth()
    {
        return Math.Max(1, ClientSize.Width - _layout.Padding.Horizontal);
    }

    private void PositionBottomRight()
    {
        Rectangle workingArea = Screen.FromPoint(Cursor.Position).WorkingArea;
        int x = workingArea.Right - Width - 16;
        int y = Math.Max(workingArea.Top + 16, workingArea.Bottom - Height - 16);
        Location = new Point(x, y);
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

    protected override void Dispose(bool disposing)
    {
        base.Dispose(disposing);

        if (disposing)
        {
            _categoryFont.Dispose();
        }
    }
}
