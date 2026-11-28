use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

pub const MIN_INTERVAL_MINUTES: u32 = 1;
pub const MAX_INTERVAL_MINUTES: u32 = 240;
pub const DEFAULT_INTERVAL_MINUTES: u32 = 30;
pub const DEFAULT_SNOOZE_MINUTES: u32 = 5;
pub const ALLOWED_SNOOZE_MINUTES: [u32; 4] = [5, 10, 15, 20];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Category {
    Posture,
    Stretch,
    Movement,
    Water,
}

impl Category {
    pub const ALL: [Category; 4] = [
        Category::Posture,
        Category::Stretch,
        Category::Movement,
        Category::Water,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Category::Posture => "posture",
            Category::Stretch => "stretch",
            Category::Movement => "movement",
            Category::Water => "water",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Category::Posture => "Posture",
            Category::Stretch => "Stretch",
            Category::Movement => "Movement",
            Category::Water => "Water",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Category::Posture => "sit a little taller",
            Category::Stretch => "loosen up",
            Category::Movement => "stand and wander",
            Category::Water => "take a sip",
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Category::Posture => "icons/user.svg",
            Category::Stretch => "icons/maximize-2.svg",
            Category::Movement => "icons/wind.svg",
            Category::Water => "icons/droplet.svg",
        }
    }

    pub fn color(self) -> u32 {
        match self {
            Category::Posture => 0x9aa8ff,
            Category::Stretch => 0xf6b482,
            Category::Movement => 0x8fe3bc,
            Category::Water => 0x7ed2f7,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    /// Kept for compatibility with the original app. New files use the
    /// per-category intervals below; this is saved as the shortest enabled one.
    pub reminder_interval_minutes: u32,
    pub posture_interval_minutes: u32,
    pub stretch_interval_minutes: u32,
    pub movement_interval_minutes: u32,
    pub water_interval_minutes: u32,
    pub snooze_minutes: u32,
    pub posture_enabled: bool,
    pub stretch_enabled: bool,
    pub movement_enabled: bool,
    pub water_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            reminder_interval_minutes: DEFAULT_INTERVAL_MINUTES,
            posture_interval_minutes: DEFAULT_INTERVAL_MINUTES,
            stretch_interval_minutes: DEFAULT_INTERVAL_MINUTES,
            movement_interval_minutes: DEFAULT_INTERVAL_MINUTES,
            water_interval_minutes: DEFAULT_INTERVAL_MINUTES,
            snooze_minutes: DEFAULT_SNOOZE_MINUTES,
            posture_enabled: true,
            stretch_enabled: true,
            movement_enabled: true,
            water_enabled: true,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct SettingsFile {
    reminder_interval_minutes: Option<u32>,
    posture_interval_minutes: Option<u32>,
    stretch_interval_minutes: Option<u32>,
    movement_interval_minutes: Option<u32>,
    water_interval_minutes: Option<u32>,
    snooze_minutes: Option<u32>,
    posture_enabled: Option<bool>,
    stretch_enabled: Option<bool>,
    movement_enabled: Option<bool>,
    water_enabled: Option<bool>,
}

impl Settings {
    fn from_file(file: SettingsFile) -> Self {
        let legacy = file
            .reminder_interval_minutes
            .unwrap_or(DEFAULT_INTERVAL_MINUTES);
        let mut settings = Self {
            reminder_interval_minutes: legacy,
            posture_interval_minutes: file.posture_interval_minutes.unwrap_or(legacy),
            stretch_interval_minutes: file.stretch_interval_minutes.unwrap_or(legacy),
            movement_interval_minutes: file.movement_interval_minutes.unwrap_or(legacy),
            water_interval_minutes: file.water_interval_minutes.unwrap_or(legacy),
            snooze_minutes: file.snooze_minutes.unwrap_or(DEFAULT_SNOOZE_MINUTES),
            posture_enabled: file.posture_enabled.unwrap_or(true),
            stretch_enabled: file.stretch_enabled.unwrap_or(true),
            movement_enabled: file.movement_enabled.unwrap_or(true),
            water_enabled: file.water_enabled.unwrap_or(true),
        };
        settings.normalize();
        settings
    }

    fn repair_interval(value: &mut u32) {
        if !(MIN_INTERVAL_MINUTES..=MAX_INTERVAL_MINUTES).contains(value) {
            *value = DEFAULT_INTERVAL_MINUTES;
        }
    }

    pub fn normalize(&mut self) {
        Self::repair_interval(&mut self.reminder_interval_minutes);
        Self::repair_interval(&mut self.posture_interval_minutes);
        Self::repair_interval(&mut self.stretch_interval_minutes);
        Self::repair_interval(&mut self.movement_interval_minutes);
        Self::repair_interval(&mut self.water_interval_minutes);
        if !ALLOWED_SNOOZE_MINUTES.contains(&self.snooze_minutes) {
            self.snooze_minutes = DEFAULT_SNOOZE_MINUTES;
        }
        if !self.has_any_category() {
            self.posture_enabled = true;
            self.stretch_enabled = true;
            self.movement_enabled = true;
            self.water_enabled = true;
        }
    }

    pub fn has_any_category(&self) -> bool {
        self.posture_enabled || self.stretch_enabled || self.movement_enabled || self.water_enabled
    }

    pub fn enabled(&self, category: Category) -> bool {
        match category {
            Category::Posture => self.posture_enabled,
            Category::Stretch => self.stretch_enabled,
            Category::Movement => self.movement_enabled,
            Category::Water => self.water_enabled,
        }
    }

    pub fn set_enabled(&mut self, category: Category, enabled: bool) {
        match category {
            Category::Posture => self.posture_enabled = enabled,
            Category::Stretch => self.stretch_enabled = enabled,
            Category::Movement => self.movement_enabled = enabled,
            Category::Water => self.water_enabled = enabled,
        }
    }

    pub fn interval(&self, category: Category) -> u32 {
        match category {
            Category::Posture => self.posture_interval_minutes,
            Category::Stretch => self.stretch_interval_minutes,
            Category::Movement => self.movement_interval_minutes,
            Category::Water => self.water_interval_minutes,
        }
    }

    pub fn set_interval(&mut self, category: Category, minutes: u32) {
        let minutes = minutes.clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES);
        match category {
            Category::Posture => self.posture_interval_minutes = minutes,
            Category::Stretch => self.stretch_interval_minutes = minutes,
            Category::Movement => self.movement_interval_minutes = minutes,
            Category::Water => self.water_interval_minutes = minutes,
        }
    }

    pub fn enabled_count(&self) -> usize {
        Category::ALL
            .iter()
            .filter(|category| self.enabled(**category))
            .count()
    }

    fn shortest_enabled_interval(&self) -> u32 {
        Category::ALL
            .iter()
            .filter(|category| self.enabled(**category))
            .map(|category| self.interval(*category))
            .min()
            .unwrap_or(DEFAULT_INTERVAL_MINUTES)
    }

    fn sync_legacy_interval(&mut self) {
        self.reminder_interval_minutes = self.shortest_enabled_interval();
    }
}

#[derive(Clone, Debug)]
pub struct Messages {
    pub posture: Vec<String>,
    pub stretch: Vec<String>,
    pub movement: Vec<String>,
    pub water: Vec<String>,
}

impl Messages {
    pub fn defaults() -> Self {
        Self {
            posture: defaults_for(Category::Posture),
            stretch: defaults_for(Category::Stretch),
            movement: defaults_for(Category::Movement),
            water: defaults_for(Category::Water),
        }
    }

    pub fn get(&self, category: Category) -> &[String] {
        match category {
            Category::Posture => &self.posture,
            Category::Stretch => &self.stretch,
            Category::Movement => &self.movement,
            Category::Water => &self.water,
        }
    }

    pub fn set(&mut self, category: Category, messages: Vec<String>) {
        match category {
            Category::Posture => self.posture = messages,
            Category::Stretch => self.stretch = messages,
            Category::Movement => self.movement = messages,
            Category::Water => self.water = messages,
        }
    }
}

fn messages_from_file(value: &serde_json::Value) -> Messages {
    let mut messages = Messages::defaults();
    for category in Category::ALL {
        if let Some(items) = value.get(category.key()).and_then(|value| value.as_array()) {
            let messages_for_category = items
                .iter()
                .filter_map(|item| item.as_str())
                .map(|message| message.trim().to_string())
                .filter(|message| !message.is_empty())
                .collect::<Vec<_>>();
            messages.set(category, messages_for_category);
        }
    }
    messages
}

pub fn data_dir() -> PathBuf {
    if let Some(dir) = std::env::var_os("STRETCHING_DATA_DIR") {
        return PathBuf::from(dir);
    }

    if cfg!(windows) {
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Stretching")
    } else if cfg!(target_os = "macos") {
        let base = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("Library")
            .join("Application Support")
            .join("Stretching")
    } else {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("share"))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        base.join("stretching")
    }
}

pub fn messages_path() -> PathBuf {
    data_dir().join("messages.json")
}

fn load_settings() -> Settings {
    let path = data_dir().join("settings.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return Settings::default();
    };
    match serde_json::from_str::<SettingsFile>(&text) {
        Ok(file) => Settings::from_file(file),
        Err(_) => Settings::default(),
    }
}

pub fn save_settings(settings: &Settings) -> io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let mut settings = settings.clone();
    settings.normalize();
    settings.sync_legacy_interval();
    let text = serde_json::to_string_pretty(&settings)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?;
    fs::write(dir.join("settings.json"), text)
}

pub fn load_messages() -> Messages {
    let path = messages_path();
    let Ok(text) = fs::read_to_string(&path) else {
        let messages = Messages::defaults();
        let _ = write_default_messages(&messages);
        return messages;
    };
    match serde_json::from_str::<serde_json::Value>(&text) {
        Ok(value) => messages_from_file(&value),
        Err(_) => Messages::defaults(),
    }
}

fn write_default_messages(messages: &Messages) -> io::Result<()> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let mut map = BTreeMap::new();
    for category in Category::ALL {
        map.insert(category.key(), messages.get(category));
    }
    let text = serde_json::to_string_pretty(&map)
        .map_err(|error| io::Error::new(io::ErrorKind::Other, error))?;
    fs::write(dir.join("messages.json"), text)
}

/// Advisory lock so a second copy cannot start its own reminder loop.
/// The file handle must stay alive for the lifetime of the process.
pub fn acquire_instance_lock() -> io::Result<Option<File>> {
    let dir = data_dir();
    fs::create_dir_all(&dir)?;
    let path = dir.join("instance.lock");
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .open(path)?;

    use fs2::FileExt;
    match file.try_lock_exclusive() {
        Ok(()) => Ok(Some(file)),
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(None),
        Err(error) => Err(error),
    }
}

pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos() as u64)
            .unwrap_or(0x9e37_79b9_7f4a_7c15);
        let seed = nanos ^ ((std::process::id() as u64) << 32) ^ 0x2545_f491_4f6c_dd1d;
        Self {
            state: if seed == 0 {
                0x9e37_79b9_7f4a_7c15
            } else {
                seed
            },
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.state = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    pub fn index(&mut self, len: usize) -> usize {
        if len == 0 {
            0
        } else {
            (self.next_u64() % len as u64) as usize
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActiveReminder {
    pub category: Option<Category>,
    pub message: String,
    pub snooze_minutes: u32,
}

pub struct AppState {
    pub settings: Settings,
    pub messages: Messages,
    pub paused: bool,
    pub popup_open: bool,
    /// Next due time for each category, indexed by `category_index`.
    pub due: [Option<SystemTime>; 4],
    /// Earliest due time for the UI and the ticker.
    pub next_due: Option<SystemTime>,
    pub next_category: Category,
    pub active_category: Option<Category>,
    /// Whether each category's next due time came from a snooze.
    pub snoozed: [bool; 4],
    pub note: Option<String>,
    last_message: Option<String>,
    rng: Rng,
}

fn category_index(category: Category) -> usize {
    match category {
        Category::Posture => 0,
        Category::Stretch => 1,
        Category::Movement => 2,
        Category::Water => 3,
    }
}

impl AppState {
    pub fn new() -> Self {
        let settings = load_settings();
        let messages = load_messages();
        let mut state = Self {
            settings,
            messages,
            paused: false,
            popup_open: false,
            due: [None; 4],
            next_due: None,
            next_category: Category::Posture,
            active_category: None,
            snoozed: [false; 4],
            note: None,
            last_message: None,
            rng: Rng::new(),
        };
        state.schedule_all();
        state
    }

    pub fn interval_for(&self, category: Category) -> Duration {
        Duration::from_secs(self.settings.interval(category) as u64 * 60)
    }

    pub fn snooze_interval(&self) -> Duration {
        Duration::from_secs(self.settings.snooze_minutes as u64 * 60)
    }

    pub fn remaining(&self) -> Option<Duration> {
        self.next_due.map(|due| {
            due.duration_since(SystemTime::now())
                .unwrap_or(Duration::ZERO)
        })
    }

    pub fn progress(&self) -> f32 {
        let Some(remaining) = self.remaining() else {
            return if self.popup_open { 1.0 } else { 0.0 };
        };
        let index = category_index(self.next_category);
        let total = if self.snoozed[index] {
            self.snooze_interval().as_secs_f32()
        } else {
            self.interval_for(self.next_category).as_secs_f32()
        }
        .max(1.0);
        1.0 - (remaining.as_secs_f32() / total).clamp(0.0, 1.0)
    }

    pub fn is_snoozed(&self, category: Category) -> bool {
        self.snoozed[category_index(category)]
    }

    pub fn available(&self, category: Category) -> bool {
        self.settings.enabled(category) && !self.messages.get(category).is_empty()
    }

    pub fn available_categories(&self) -> Vec<Category> {
        Category::ALL
            .iter()
            .copied()
            .filter(|category| self.available(*category))
            .collect()
    }

    fn schedule_category(&mut self, category: Category, delay: Duration, snoozed: bool) {
        self.due[category_index(category)] = Some(SystemTime::now() + delay);
        self.snoozed[category_index(category)] = snoozed;
    }

    fn clear_category(&mut self, category: Category) {
        self.due[category_index(category)] = None;
        self.snoozed[category_index(category)] = false;
    }

    pub fn schedule_all(&mut self) {
        for category in Category::ALL {
            if self.available(category) {
                let interval = self.interval_for(category);
                self.schedule_category(category, interval, false);
            } else {
                self.clear_category(category);
            }
        }
        self.recompute_next();
    }

    fn recompute_next(&mut self) {
        let mut best: Option<(Category, SystemTime)> = None;
        for category in Category::ALL {
            if !self.available(category) {
                continue;
            }
            let Some(due) = self.due[category_index(category)] else {
                continue;
            };
            if best.map_or(true, |(_, current)| due < current) {
                best = Some((category, due));
            }
        }
        self.next_due = best.map(|(_, due)| due);
        if let Some((category, _)) = best {
            self.next_category = category;
        }
    }

    fn pick_message(&mut self, category: Category) -> String {
        let messages = self.messages.get(category);
        if messages.is_empty() {
            return FALLBACK_MESSAGE.to_string();
        }
        let mut candidates: Vec<&String> = messages
            .iter()
            .filter(|message| {
                !(messages.len() > 1 && self.last_message.as_deref() == Some(message.as_str()))
            })
            .collect();
        if candidates.is_empty() {
            candidates = messages.iter().collect();
        }
        let index = self.rng.index(candidates.len());
        candidates[index].clone()
    }

    pub fn start_reminder(&mut self) -> ActiveReminder {
        let available = self.available_categories();
        let category = if available.is_empty() {
            None
        } else if available.contains(&self.next_category) {
            Some(self.next_category)
        } else {
            Some(available[0])
        };

        let message = match category {
            Some(category) => self.pick_message(category),
            None => FALLBACK_MESSAGE.to_string(),
        };

        if let Some(category) = category {
            self.clear_category(category);
            self.next_category = category;
            self.active_category = Some(category);
        } else {
            self.active_category = None;
        }

        self.last_message = Some(message.clone());
        self.popup_open = true;
        self.next_due = None;

        ActiveReminder {
            category,
            message,
            snooze_minutes: self.settings.snooze_minutes,
        }
    }

    fn finish_active(&mut self, delay: Duration, snoozed: bool) {
        let active = self.active_category.take();
        if let Some(category) = active {
            if !self.paused && self.available(category) {
                self.schedule_category(category, delay, snoozed);
            }
        }
        self.popup_open = false;
        self.recompute_next();
    }

    pub fn dismiss(&mut self) {
        let delay = self
            .active_category
            .map(|category| self.interval_for(category))
            .unwrap_or_else(|| self.interval_for(self.next_category));
        self.finish_active(delay, false);
    }

    pub fn snooze(&mut self) {
        let delay = self.snooze_interval();
        self.finish_active(delay, true);
    }

    /// Used when showing the reminder window failed: put the category back on
    /// its normal schedule instead of leaving it unscheduled.
    #[allow(dead_code)]
    pub fn cancel_reminder(&mut self) {
        let delay = self
            .active_category
            .map(|category| self.interval_for(category))
            .unwrap_or_else(|| self.interval_for(self.next_category));
        self.finish_active(delay, false);
    }

    pub fn toggle_pause(&mut self) {
        if self.popup_open {
            return;
        }
        if self.paused {
            self.paused = false;
            self.schedule_all();
            self.note = None;
        } else {
            self.paused = true;
            self.due = [None; 4];
            self.snoozed = [false; 4];
            self.next_due = None;
            self.note = None;
        }
    }

    pub fn set_interval(&mut self, category: Category, minutes: u32) {
        let minutes = minutes.clamp(MIN_INTERVAL_MINUTES, MAX_INTERVAL_MINUTES);
        if minutes == self.settings.interval(category) {
            return;
        }
        self.settings.set_interval(category, minutes);
        self.save();

        if !self.paused && !(self.popup_open && self.active_category == Some(category)) {
            if self.available(category) {
                let interval = self.interval_for(category);
                self.schedule_category(category, interval, false);
            } else {
                self.clear_category(category);
            }
        }
        self.recompute_next();
    }

    pub fn set_snooze(&mut self, minutes: u32) {
        if !ALLOWED_SNOOZE_MINUTES.contains(&minutes) {
            return;
        }
        if minutes == self.settings.snooze_minutes {
            return;
        }
        self.settings.snooze_minutes = minutes;
        self.save();
    }

    pub fn toggle_category(&mut self, category: Category) {
        let enabled = self.settings.enabled(category);
        if enabled && self.settings.enabled_count() <= 1 {
            self.note = Some("Keep at least one reminder on.".to_string());
            return;
        }
        self.settings.set_enabled(category, !enabled);
        self.save();

        if !enabled {
            if !self.paused {
                let interval = self.interval_for(category);
                self.schedule_category(category, interval, false);
            }
        } else {
            self.clear_category(category);
        }
        self.recompute_next();
        self.note = None;
    }

    pub fn reload_messages(&mut self) {
        self.messages = load_messages();
        for category in Category::ALL {
            if !self.available(category) {
                self.clear_category(category);
            } else if !self.paused
                && self.due[category_index(category)].is_none()
                && !(self.popup_open && self.active_category == Some(category))
            {
                let interval = self.interval_for(category);
                self.schedule_category(category, interval, false);
            }
        }
        self.recompute_next();

        let count = self.available_categories().len();
        self.note = Some(if count == 0 {
            "No messages available. Add some to messages.json.".to_string()
        } else {
            "Messages reloaded.".to_string()
        });
    }

    fn save(&mut self) {
        match save_settings(&self.settings) {
            Ok(()) => self.note = None,
            Err(_) => self.note = Some("Could not save settings.".to_string()),
        }
    }
}

pub const FALLBACK_CATEGORY_NAME: &str = "Reminder";
pub const FALLBACK_MESSAGE: &str = "No reminder messages are available.";

fn defaults_for(category: Category) -> Vec<String> {
    let messages: &[&str] = match category {
        Category::Posture => POSTURE_MESSAGES,
        Category::Stretch => STRETCH_MESSAGES,
        Category::Movement => MOVEMENT_MESSAGES,
        Category::Water => WATER_MESSAGES,
    };
    messages.iter().map(|message| message.to_string()).collect()
}

const POSTURE_MESSAGES: &[&str] = &[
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
    "A little posture reset wouldn't hurt.",
];

const STRETCH_MESSAGES: &[&str] = &[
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
    "Time to get out of that stiff position.",
];

const MOVEMENT_MESSAGES: &[&str] = &[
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
    "Take a little time away. Come back fresh.",
];

const WATER_MESSAGES: &[&str] = &[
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
    "Quick pit stop for some water.",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_normalize_repairs_bad_values() {
        let mut settings = Settings {
            reminder_interval_minutes: 0,
            posture_interval_minutes: 300,
            stretch_interval_minutes: 0,
            movement_interval_minutes: 60,
            water_interval_minutes: 45,
            snooze_minutes: 7,
            posture_enabled: false,
            stretch_enabled: false,
            movement_enabled: false,
            water_enabled: false,
        };
        settings.normalize();
        assert_eq!(settings.reminder_interval_minutes, DEFAULT_INTERVAL_MINUTES);
        assert_eq!(settings.posture_interval_minutes, DEFAULT_INTERVAL_MINUTES);
        assert_eq!(settings.stretch_interval_minutes, DEFAULT_INTERVAL_MINUTES);
        assert_eq!(settings.movement_interval_minutes, 60);
        assert_eq!(settings.water_interval_minutes, 45);
        assert_eq!(settings.snooze_minutes, DEFAULT_SNOOZE_MINUTES);
        assert!(settings.has_any_category());
        assert_eq!(settings.enabled_count(), 4);
    }

    #[test]
    fn old_settings_file_migrates_to_per_category_intervals() {
        let file: SettingsFile =
            serde_json::from_str(r#"{"reminderIntervalMinutes":45,"snoozeMinutes":10}"#)
                .expect("valid settings");
        let settings = Settings::from_file(file);
        for category in Category::ALL {
            assert_eq!(settings.interval(category), 45);
        }
        assert_eq!(settings.snooze_minutes, 10);
    }

    #[test]
    fn per_category_intervals_are_independent() {
        let file: SettingsFile = serde_json::from_str(
            r#"{
                "postureIntervalMinutes": 20,
                "stretchIntervalMinutes": 40,
                "movementIntervalMinutes": 60,
                "waterIntervalMinutes": 90
            }"#,
        )
        .expect("valid settings");
        let settings = Settings::from_file(file);
        assert_eq!(settings.interval(Category::Posture), 20);
        assert_eq!(settings.interval(Category::Stretch), 40);
        assert_eq!(settings.interval(Category::Movement), 60);
        assert_eq!(settings.interval(Category::Water), 90);
    }

    #[test]
    fn default_messages_cover_every_category() {
        let messages = Messages::defaults();
        for category in Category::ALL {
            assert!(
                !messages.get(category).is_empty(),
                "{} has no messages",
                category.name()
            );
        }
    }

    #[test]
    fn messages_file_keeps_empty_arrays_and_falls_back_for_missing_keys() {
        let value = serde_json::json!({
            "posture": ["  sit up  ", "", "   "],
            "water": []
        });
        let messages = messages_from_file(&value);
        assert_eq!(messages.posture, vec!["sit up".to_string()]);
        assert!(messages.water.is_empty());
        assert!(!messages.movement.is_empty());
        assert_eq!(messages.stretch, Messages::defaults().stretch);
    }

    #[test]
    fn rng_stays_in_range() {
        let mut rng = Rng::new();
        assert_eq!(rng.index(0), 0);
        for _ in 0..1_000 {
            assert!(rng.index(7) < 7);
        }
    }
}
