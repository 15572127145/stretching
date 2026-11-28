using System.Drawing;
using System.Windows.Forms;

namespace Stretching;

internal sealed class ReminderForm : Form
{
    private readonly CheckBox _postureCheckBox;
    private readonly CheckBox _stretchCheckBox;
    private readonly CheckBox _movementCheckBox;
    private readonly CheckBox _waterCheckBox;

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
        ClientSize = new Size(360, 260);

        var messageLabel = new Label
        {
            Text = "Time for a quick break.\r\n\r\nTick off what you did.",
            Dock = DockStyle.Fill,
            TextAlign = ContentAlignment.MiddleLeft,
            Padding = new Padding(16, 12, 16, 4),
            TabIndex = 0
        };

        _postureCheckBox = CreateCategoryCheckBox("&Posture", 0);
        _stretchCheckBox = CreateCategoryCheckBox("S&tretch", 1);
        _movementCheckBox = CreateCategoryCheckBox("&Movement", 2);
        _waterCheckBox = CreateCategoryCheckBox("&Water", 3);

        var categoryPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.TopDown,
            WrapContents = false,
            Padding = new Padding(16, 0, 16, 0),
            Margin = new Padding(0),
            TabIndex = 1
        };
        categoryPanel.Controls.Add(_postureCheckBox);
        categoryPanel.Controls.Add(_stretchCheckBox);
        categoryPanel.Controls.Add(_movementCheckBox);
        categoryPanel.Controls.Add(_waterCheckBox);

        var doneButton = new Button
        {
            Text = "&Done",
            AutoSize = true,
            TabIndex = 0
        };
        doneButton.Click += (_, _) => Dismiss();

        var snoozeButton = new Button
        {
            Text = "&Snooze 5 min",
            AutoSize = true,
            TabIndex = 1
        };
        snoozeButton.Click += (_, _) => Snooze();

        var buttonPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.RightToLeft,
            Padding = new Padding(16, 8, 16, 16),
            Margin = new Padding(0),
            TabIndex = 2
        };
        buttonPanel.Controls.Add(doneButton);
        buttonPanel.Controls.Add(snoozeButton);

        var layout = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            ColumnCount = 1,
            RowCount = 3
        };
        layout.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100F));
        layout.RowStyles.Add(new RowStyle(SizeType.Percent, 100F));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.Controls.Add(messageLabel, 0, 0);
        layout.Controls.Add(categoryPanel, 0, 1);
        layout.Controls.Add(buttonPanel, 0, 2);

        Controls.Add(layout);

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

    public void ShowReminder(AppSettings settings)
    {
        _postureCheckBox.Visible = settings.PostureEnabled;
        _stretchCheckBox.Visible = settings.StretchEnabled;
        _movementCheckBox.Visible = settings.MovementEnabled;
        _waterCheckBox.Visible = settings.WaterEnabled;

        _postureCheckBox.Checked = false;
        _stretchCheckBox.Checked = false;
        _movementCheckBox.Checked = false;
        _waterCheckBox.Checked = false;

        PositionBottomRight();
        Show();
        Activate();
    }

    private static CheckBox CreateCategoryCheckBox(string text, int tabIndex)
    {
        return new CheckBox
        {
            Text = text,
            AutoSize = true,
            Margin = new Padding(0, 2, 0, 2),
            TabIndex = tabIndex
        };
    }

    private void PositionBottomRight()
    {
        Rectangle workingArea = Screen.FromPoint(Cursor.Position).WorkingArea;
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
