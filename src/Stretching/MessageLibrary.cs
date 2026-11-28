using System.Text.Json;

namespace Stretching;

internal static class MessageLibrary
{
    private static readonly string MessagesDirectory = Path.Combine(
        Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
        "Stretching");

    private static readonly string MessagesPath = Path.Combine(MessagesDirectory, "messages.json");

    private static readonly JsonSerializerOptions JsonOptions = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.CamelCase,
        PropertyNameCaseInsensitive = true,
        WriteIndented = true
    };

    private static string[] _posture = ReminderMessages.GetDefaultMessages(ReminderCategory.Posture);
    private static string[] _stretch = ReminderMessages.GetDefaultMessages(ReminderCategory.Stretch);
    private static string[] _movement = ReminderMessages.GetDefaultMessages(ReminderCategory.Movement);
    private static string[] _water = ReminderMessages.GetDefaultMessages(ReminderCategory.Water);

    public static void Load()
    {
        ResetToDefaults();
        EnsureDefaultFile();
        LoadFromFile();
    }

    private static void ResetToDefaults()
    {
        _posture = ReminderMessages.GetDefaultMessages(ReminderCategory.Posture);
        _stretch = ReminderMessages.GetDefaultMessages(ReminderCategory.Stretch);
        _movement = ReminderMessages.GetDefaultMessages(ReminderCategory.Movement);
        _water = ReminderMessages.GetDefaultMessages(ReminderCategory.Water);
    }

    public static string[] GetMessages(ReminderCategory category)
    {
        return category switch
        {
            ReminderCategory.Posture => _posture,
            ReminderCategory.Stretch => _stretch,
            ReminderCategory.Movement => _movement,
            ReminderCategory.Water => _water,
            _ => Array.Empty<string>()
        };
    }

    private static void EnsureDefaultFile()
    {
        try
        {
            if (File.Exists(MessagesPath))
            {
                return;
            }

            Directory.CreateDirectory(MessagesDirectory);

            var defaults = new Dictionary<string, string[]>
            {
                ["posture"] = ReminderMessages.GetDefaultMessages(ReminderCategory.Posture),
                ["stretch"] = ReminderMessages.GetDefaultMessages(ReminderCategory.Stretch),
                ["movement"] = ReminderMessages.GetDefaultMessages(ReminderCategory.Movement),
                ["water"] = ReminderMessages.GetDefaultMessages(ReminderCategory.Water)
            };

            File.WriteAllText(MessagesPath, JsonSerializer.Serialize(defaults, JsonOptions));
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException)
        {
            // Keep built-in defaults in memory.
        }
    }

    private static void LoadFromFile()
    {
        try
        {
            if (!File.Exists(MessagesPath))
            {
                return;
            }

            MessagesFile? file = JsonSerializer.Deserialize<MessagesFile>(
                File.ReadAllText(MessagesPath),
                JsonOptions);

            if (file is null)
            {
                return;
            }

            _posture = Resolve(file.Posture, ReminderCategory.Posture);
            _stretch = Resolve(file.Stretch, ReminderCategory.Stretch);
            _movement = Resolve(file.Movement, ReminderCategory.Movement);
            _water = Resolve(file.Water, ReminderCategory.Water);
        }
        catch (Exception ex) when (ex is IOException or UnauthorizedAccessException or JsonException)
        {
            // Fall back to built-in defaults; never overwrite the user's file.
            ResetToDefaults();
        }
    }

    private static string[] Resolve(JsonElement value, ReminderCategory category)
    {
        if (value.ValueKind != JsonValueKind.Array)
        {
            return ReminderMessages.GetDefaultMessages(category);
        }

        var messages = new List<string>();
        foreach (JsonElement item in value.EnumerateArray())
        {
            if (item.ValueKind != JsonValueKind.String)
            {
                continue;
            }

            string? message = item.GetString();
            if (!string.IsNullOrWhiteSpace(message))
            {
                messages.Add(message.Trim());
            }
        }

        return messages.ToArray();
    }
}

internal sealed class MessagesFile
{
    public JsonElement Posture { get; set; }
    public JsonElement Stretch { get; set; }
    public JsonElement Movement { get; set; }
    public JsonElement Water { get; set; }
}
