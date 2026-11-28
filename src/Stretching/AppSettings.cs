using System.Text.Json;

namespace Stretching;

internal sealed class AppSettings
{
    public const int DefaultIntervalMinutes = 30;
    public const int MinIntervalMinutes = 1;
    public const int MaxIntervalMinutes = 240;
    public const int DefaultSnoozeMinutes = 5;

    public static readonly int[] AllowedSnoozeMinutes = { 5, 10, 15, 20 };

    private static readonly string SettingsDirectory = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "Stretching");

    private static readonly string SettingsPath = Path.Combine(SettingsDirectory, "settings.json");

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        WriteIndented = true
    };

    public int ReminderIntervalMinutes { get; set; } = DefaultIntervalMinutes;
    public int SnoozeMinutes { get; set; } = DefaultSnoozeMinutes;
    public bool PostureEnabled { get; set; } = true;
    public bool StretchEnabled { get; set; } = true;
    public bool MovementEnabled { get; set; } = true;
    public bool WaterEnabled { get; set; } = true;

    public static AppSettings Load()
    {
        try
        {
            if (!File.Exists(SettingsPath))
            {
                return new AppSettings();
            }

            AppSettings? settings = JsonSerializer.Deserialize<AppSettings>(
                File.ReadAllText(SettingsPath),
                JsonOptions);

            if (settings is null)
            {
                return new AppSettings();
            }

            settings.Normalize();
            return settings;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException)
        {
            return new AppSettings();
        }
    }

    public bool HasAtLeastOneCategoryEnabled()
    {
        return PostureEnabled || StretchEnabled || MovementEnabled || WaterEnabled;
    }

    public bool TrySave()
    {
        try
        {
            Normalize();
            Directory.CreateDirectory(SettingsDirectory);
            File.WriteAllText(SettingsPath, JsonSerializer.Serialize(this, JsonOptions));
            return true;
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            return false;
        }
    }

    private void Normalize()
    {
        if (ReminderIntervalMinutes is < MinIntervalMinutes or > MaxIntervalMinutes)
        {
            ReminderIntervalMinutes = DefaultIntervalMinutes;
        }

        if (Array.IndexOf(AllowedSnoozeMinutes, SnoozeMinutes) < 0)
        {
            SnoozeMinutes = DefaultSnoozeMinutes;
        }

        if (!HasAtLeastOneCategoryEnabled())
        {
            PostureEnabled = true;
            StretchEnabled = true;
            MovementEnabled = true;
            WaterEnabled = true;
        }
    }
}
