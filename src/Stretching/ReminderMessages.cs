namespace Stretching;

internal enum ReminderCategory
{
    Posture,
    Stretch,
    Movement,
    Water
}

internal static class ReminderMessages
{
    public const string FallbackCategoryName = "Reminder";
    public const string FallbackMessage = "No reminder messages are available.";

    private static readonly string[] PostureMessages =
    {
        "How's your posture looking right now?",
        "Give your shoulders a quick check.",
        "You've inched closer to the screen again, haven't you?",
        "Is your chair doing its job?",
        "Unclench your jaw. Relax your shoulders.",
        "Getting a little too comfortable slouching?",
        "Could your back use a little more support?",
        "Take a second to settle into a more comfortable position.",
        "How's your neck feeling?",
        "You don't need to sit perfectly. Just comfortably.",
        "Give yourself a little more room to breathe.",
        "Your shoulders don't need to be up by your ears.",
        "Have a look at how you're sitting. Anything worth adjusting?",
        "Leaning on one side again? Switch it up.",
        "Maybe move the screen a little closer instead of leaning toward it.",
        "Relax. You don't need to hold all that tension.",
        "How comfortable is your setup right now?",
        "Your wrists doing okay where they are?",
        "A small adjustment now might save some discomfort later.",
        "You've been in that position for a while. Shift around a little.",
        "Looking down at your screen? Bring it up a bit if you can.",
        "Quick check. Are you sitting comfortably?",
        "Let your back rest against the chair for a moment.",
        "No need to hold yourself rigid. Find a relaxed position.",
        "A little posture reset wouldn't hurt."
    };

    private static readonly string[] StretchMessages =
    {
        "Feeling a little stiff? Loosen up a bit.",
        "Roll your shoulders back a few times.",
        "Give your neck a break from looking at that screen.",
        "Reach up, stretch out, and take a breath.",
        "Anything feeling a little tight today?",
        "Try a gentle stretch for those wrists.",
        "Take a moment to loosen whatever feels tight.",
        "Lean back and give your upper body a little stretch.",
        "Shake your arms out. You've been typing for a while.",
        "Fancy a quick stretch?",
        "Give those hands a break. Open and close them a few times.",
        "Stretch your arms overhead if you've got the room.",
        "Turn gently from side to side. Unwind a little.",
        "Your shoulders could probably use a break.",
        "Stretch out that desk-day tension.",
        "Take a moment to loosen up. No rush.",
        "Gently stretch your wrists and fingers.",
        "Feeling a bit wound up? Take a breath and stretch.",
        "Stand up and give yourself a proper stretch if you feel like it.",
        "Shake off the stiffness.",
        "Reach out, stretch those arms, and reset.",
        "How about giving those muscles a break?",
        "A little movement might ease that stiffness.",
        "Find whatever feels tight and give it some attention.",
        "Time to get out of that stiff position."
    };

    private static readonly string[] MovementMessages =
    {
        "Been sitting for a while. Fancy getting up?",
        "How about a change of scenery?",
        "Could use a little walk, couldn't you?",
        "Still glued to that chair?",
        "Time to step away for a bit.",
        "A quick wander might clear your head.",
        "When was the last time you got up?",
        "Fancy a little break from the screen?",
        "Might be nice to get out of that chair.",
        "Go stretch your legs for a bit.",
        "A little fresh air wouldn't hurt.",
        "How about a quick wander around?",
        "Take a breather. You've been at it a while.",
        "Your chair's had enough of you. Maybe.",
        "Could do with a change of pace?",
        "Give yourself a minute away from the desk.",
        "Still sitting in the same spot? Time to change that.",
        "A little walk might do you good.",
        "Step away. The screen can wait.",
        "Fancy moving around for a minute?",
        "Time for a little break from being desk-bound.",
        "Go see what's happening outside your workspace.",
        "A quick reset might be just what you need.",
        "Been a while since you moved? No time like now.",
        "Take a little time away. Come back fresh."
    };

    private static readonly string[] WaterMessages =
    {
        "Had some water lately?",
        "Your water bottle looking a little neglected?",
        "Go on, have a few sips.",
        "Running on coffee again?",
        "Fancy a drink of water?",
        "A little hydration check.",
        "Don't wait until you're thirsty. Grab a drink.",
        "Been a busy day? Don't forget to hydrate.",
        "Take a sip, then carry on.",
        "Water wouldn't be a bad idea right now.",
        "When did you last refill your glass?",
        "Your water's still there, you know.",
        "A drink of water sounds pretty good right now.",
        "Keep yourself topped up.",
        "Forgotten about your water again? Go grab some.",
        "Time to give that water bottle some attention.",
        "Take a moment. Have a drink.",
        "Your body's been busy today. Keep the water coming.",
        "Go grab some water while you're thinking about it.",
        "Water break? It's an easy win.",
        "A few sips now. Back to whatever you were doing.",
        "Have you been keeping up with the water today?",
        "Don't let that glass sit there full all day.",
        "Hydrate, then get back to it.",
        "Quick pit stop for some water."
    };

    public static string[] GetDefaultMessages(ReminderCategory category)
    {
        return category switch
        {
            ReminderCategory.Posture => PostureMessages,
            ReminderCategory.Stretch => StretchMessages,
            ReminderCategory.Movement => MovementMessages,
            ReminderCategory.Water => WaterMessages,
            _ => Array.Empty<string>()
        };
    }

    public static string GetCategoryName(ReminderCategory category)
    {
        return category switch
        {
            ReminderCategory.Posture => "Posture",
            ReminderCategory.Stretch => "Stretch",
            ReminderCategory.Movement => "Movement",
            ReminderCategory.Water => "Water",
            _ => FallbackCategoryName
        };
    }
}
