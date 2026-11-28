using System.Drawing;
using System.Windows.Forms;

namespace Stretching;

internal sealed class SettingsForm : Form
{
    private readonly NumericUpDown _intervalInput;
    private readonly ComboBox _snoozeInput;
    private readonly CheckBox _postureCheckBox;
    private readonly CheckBox _stretchCheckBox;
    private readonly CheckBox _movementCheckBox;
    private readonly CheckBox _waterCheckBox;

    public SettingsForm()
    {
        Text = "Stretching Settings";
        FormBorderStyle = FormBorderStyle.FixedDialog;
        StartPosition = FormStartPosition.CenterScreen;
        ShowInTaskbar = false;
        ShowIcon = false;
        MinimizeBox = false;
        MaximizeBox = false;
        AutoScaleDimensions = new SizeF(7F, 15F);
        AutoScaleMode = AutoScaleMode.Font;
        ClientSize = new Size(340, 300);

        _intervalInput = new NumericUpDown
        {
            Minimum = AppSettings.MinIntervalMinutes,
            Maximum = AppSettings.MaxIntervalMinutes,
            Value = AppSettings.DefaultIntervalMinutes,
            Width = 80,
            Margin = new Padding(6, 0, 6, 0),
            TabIndex = 0,
            AccessibleName = "Reminder interval in minutes",
            AccessibleDescription = "How often the reminder popup appears."
        };

        _snoozeInput = new ComboBox
        {
            DropDownStyle = ComboBoxStyle.DropDownList,
            Width = 60,
            Margin = new Padding(6, 0, 6, 0),
            TabIndex = 0,
            AccessibleName = "Snooze duration in minutes",
            AccessibleDescription = "How long Snooze postpones the next reminder."
        };
        foreach (int minutes in AppSettings.AllowedSnoozeMinutes)
        {
            _snoozeInput.Items.Add(minutes);
        }
        _snoozeInput.SelectedIndex = Array.IndexOf(AppSettings.AllowedSnoozeMinutes, AppSettings.DefaultSnoozeMinutes);

        var intervalPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            FlowDirection = FlowDirection.LeftToRight,
            WrapContents = false,
            Margin = new Padding(0, 0, 0, 12),
            TabIndex = 0
        };
        intervalPanel.Controls.Add(new Label
        {
            Text = "Remind me every",
            AutoSize = true,
            Margin = new Padding(0, 6, 6, 0)
        });
        intervalPanel.Controls.Add(_intervalInput);
        intervalPanel.Controls.Add(new Label
        {
            Text = "minutes",
            AutoSize = true,
            Margin = new Padding(6, 6, 0, 0)
        });

        var snoozePanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            FlowDirection = FlowDirection.LeftToRight,
            WrapContents = false,
            Margin = new Padding(0, 0, 0, 12),
            TabIndex = 1
        };
        snoozePanel.Controls.Add(new Label
        {
            Text = "Snooze for",
            AutoSize = true,
            Margin = new Padding(0, 6, 6, 0)
        });
        snoozePanel.Controls.Add(_snoozeInput);
        snoozePanel.Controls.Add(new Label
        {
            Text = "minutes",
            AutoSize = true,
            Margin = new Padding(6, 6, 0, 0)
        });

        _postureCheckBox = CreateCategoryCheckBox("&Posture", 0);
        _stretchCheckBox = CreateCategoryCheckBox("S&tretch", 1);
        _movementCheckBox = CreateCategoryCheckBox("&Movement", 2);
        _waterCheckBox = CreateCategoryCheckBox("&Water", 3);

        var categoryPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            FlowDirection = FlowDirection.TopDown,
            WrapContents = false,
            Margin = new Padding(0),
            TabIndex = 2
        };
        categoryPanel.Controls.Add(new Label
        {
            Text = "Remind me about:",
            AutoSize = true,
            Margin = new Padding(0, 0, 0, 4)
        });
        categoryPanel.Controls.Add(_postureCheckBox);
        categoryPanel.Controls.Add(_stretchCheckBox);
        categoryPanel.Controls.Add(_movementCheckBox);
        categoryPanel.Controls.Add(_waterCheckBox);

        var saveButton = new Button
        {
            Text = "&Save",
            AutoSize = true,
            TabIndex = 0
        };
        saveButton.Click += (_, _) => SaveRequested?.Invoke(this, EventArgs.Empty);

        var cancelButton = new Button
        {
            Text = "&Cancel",
            AutoSize = true,
            TabIndex = 1
        };
        cancelButton.Click += (_, _) => Hide();

        var buttonPanel = new FlowLayoutPanel
        {
            AutoSize = true,
            AutoSizeMode = AutoSizeMode.GrowAndShrink,
            Dock = DockStyle.Fill,
            FlowDirection = FlowDirection.RightToLeft,
            Margin = new Padding(0),
            TabIndex = 3
        };
        buttonPanel.Controls.Add(saveButton);
        buttonPanel.Controls.Add(cancelButton);

        var layout = new TableLayoutPanel
        {
            Dock = DockStyle.Fill,
            ColumnCount = 1,
            RowCount = 5,
            Padding = new Padding(16)
        };
        layout.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100F));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.RowStyles.Add(new RowStyle(SizeType.Percent, 100F));
        layout.RowStyles.Add(new RowStyle(SizeType.AutoSize));
        layout.Controls.Add(intervalPanel, 0, 0);
        layout.Controls.Add(snoozePanel, 0, 1);
        layout.Controls.Add(categoryPanel, 0, 2);
        layout.Controls.Add(buttonPanel, 0, 4);

        Controls.Add(layout);

        AcceptButton = saveButton;
        CancelButton = cancelButton;
        FormClosing += OnFormClosing;
    }

    public event EventHandler? SaveRequested;

    public void LoadSettings(AppSettings settings)
    {
        _intervalInput.Value = settings.ReminderIntervalMinutes;

        int snoozeIndex = Array.IndexOf(AppSettings.AllowedSnoozeMinutes, settings.SnoozeMinutes);
        _snoozeInput.SelectedIndex = snoozeIndex >= 0 ? snoozeIndex : 0;

        _postureCheckBox.Checked = settings.PostureEnabled;
        _stretchCheckBox.Checked = settings.StretchEnabled;
        _movementCheckBox.Checked = settings.MovementEnabled;
        _waterCheckBox.Checked = settings.WaterEnabled;
    }

    public AppSettings BuildSettings()
    {
        int snoozeIndex = _snoozeInput.SelectedIndex;
        int snoozeMinutes = snoozeIndex >= 0
            ? AppSettings.AllowedSnoozeMinutes[snoozeIndex]
            : AppSettings.DefaultSnoozeMinutes;

        return new AppSettings
        {
            ReminderIntervalMinutes = (int)_intervalInput.Value,
            SnoozeMinutes = snoozeMinutes,
            PostureEnabled = _postureCheckBox.Checked,
            StretchEnabled = _stretchCheckBox.Checked,
            MovementEnabled = _movementCheckBox.Checked,
            WaterEnabled = _waterCheckBox.Checked
        };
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

    private void OnFormClosing(object? sender, FormClosingEventArgs e)
    {
        if (e.CloseReason == CloseReason.UserClosing)
        {
            e.Cancel = true;
            Hide();
        }
    }
}
