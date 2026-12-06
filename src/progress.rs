//! The progress file: the settings, the misses and the touch times per key and the best keys.
//!
//! Native builds save to `~/.config/claudralingo/progress.json` (or `$XDG_CONFIG_HOME`,
//! `%APPDATA%\claudralingo` on Windows), the web
//! build to the `localStorage` of the browser.
use std::collections::BTreeMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::klavaro::accuracy::Accuracy;
use crate::layout::LayoutId;
use crate::theme::ThemeMode;

/// The sessions kept per layout, the browser storage is a few megabytes.
const MAX_SESSIONS: usize = 5000;
/// The keys with less touches are not ranked.
const MIN_TOUCHES_TO_RANK: u64 = 20;
const N_RANKED_KEYS: usize = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ExerciseMode {
    #[default]
    Basic,
    /// The keys of the layers, row by row, see [`crate::course`].
    Layers,
    /// The keys most needed, at the start of a session.
    Review,
    Adaptability,
    Velocity,
    Fluidness,
    /// Famous quotes with their authors, see [`crate::quotes`].
    Quotes,
    /// Positive affirmations, see [`crate::quotes`].
    Affirmations,
    /// A text pasted by the user, see [`crate::pasted`].
    Custom,
    /// The keys of one finger, up and down its column.
    Fingers,
    /// The middle and the index finger of the left hand in turns, in alternating case.
    BounceLeft,
    BounceRight,
    /// Escape, the arrows, the numbers, the symbols and the Ctrl and Alt shortcuts.
    Shortcuts,
    /// The words of HSK 1 to 4, written with a pen and typed in pinyin, see [`crate::hanzi`].
    Hanzi,
    /// Spencerian script and Copperplate on their guide sheets, see [`crate::penmanship`].
    Penmanship,
    /// A book of the books folder, chapter after chapter, see [`crate::books`].
    Book,
    /// The words marked in the translated texts, five at a time: each typed five times, then its
    /// English, with its meanings and their uses under the text, see [`crate::vocab::draw_drill`].
    Words,
    /// A sentence of the marked words, typed with its English and the dictionary entries of its
    /// marked words under it, see [`crate::vocab::draw_sentence`].
    Sentences,
}

impl ExerciseMode {
    pub const ALL: [ExerciseMode; 18] = [
        ExerciseMode::Basic,
        ExerciseMode::Layers,
        ExerciseMode::Review,
        ExerciseMode::Adaptability,
        ExerciseMode::Velocity,
        ExerciseMode::Fluidness,
        ExerciseMode::Quotes,
        ExerciseMode::Affirmations,
        ExerciseMode::Custom,
        ExerciseMode::Fingers,
        ExerciseMode::BounceLeft,
        ExerciseMode::BounceRight,
        ExerciseMode::Shortcuts,
        ExerciseMode::Book,
        ExerciseMode::Words,
        ExerciseMode::Sentences,
        ExerciseMode::Hanzi,
        ExerciseMode::Penmanship,
    ];

    pub fn name(self) -> &'static str {
        match self {
            ExerciseMode::Basic => "Basic course",
            ExerciseMode::Layers => "Layer course",
            ExerciseMode::Review => "Warm-up: weak keys",
            ExerciseMode::Adaptability => "Adaptability",
            ExerciseMode::Velocity => "Random words",
            ExerciseMode::Fluidness => "Fluidness",
            ExerciseMode::Quotes => "Quotes",
            ExerciseMode::Affirmations => "Affirmations",
            ExerciseMode::Custom => "Your text (paste)",
            ExerciseMode::Fingers => "Finger drill",
            ExerciseMode::BounceLeft => "aLtErNaTe - Left",
            ExerciseMode::BounceRight => "aLtErNaTe - Right",
            ExerciseMode::Shortcuts => "Shortcuts & keys",
            ExerciseMode::Hanzi => "Hanzi (HSK 1-4)",
            ExerciseMode::Penmanship => "Spencerian & Copperplate",
            ExerciseMode::Book => "Book",
            ExerciseMode::Words => "Type your words",
            ExerciseMode::Sentences => "Your sentences",
        }
    }

    /// The exercises with a text typed through the Klavaro tutor.
    pub fn is_typing(self) -> bool {
        !matches!(self, ExerciseMode::Shortcuts | ExerciseMode::Hanzi | ExerciseMode::Penmanship)
    }

    pub fn subject(self) -> Subject {
        match self {
            ExerciseMode::Hanzi => Subject::Hanzi,
            ExerciseMode::Penmanship => Subject::Penmanship,
            ExerciseMode::Book | ExerciseMode::Words | ExerciseMode::Sentences => Subject::Translation,
            _ => Subject::Typing,
        }
    }
}

/// What is learned, a card of the main menu: each has its own lessons panel and statistics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Subject {
    #[default]
    Typing,
    /// The books, the words marked in their translation and the sentences of those words: typed
    /// as the touch typing is, a card of its own on the main menu (2026-11-27).
    Translation,
    Hanzi,
    Penmanship,
}

impl Subject {
    pub const ALL: [Subject; 4] = [Subject::Typing, Subject::Translation, Subject::Hanzi, Subject::Penmanship];

    /// Typed through the Klavaro tutor, on the keyboard and the hands of the touch typing.
    pub fn is_typed(self) -> bool {
        matches!(self, Subject::Typing | Subject::Translation)
    }

    pub fn name(self) -> &'static str {
        match self {
            Subject::Typing => "Touch typing",
            // The card of the books: they are read for speed as well as translated.
            Subject::Translation => "Books",
            Subject::Hanzi => "Hanzi",
            Subject::Penmanship => "Penmanship",
        }
    }

    /// The exercises of the subject.
    pub fn modes(self) -> &'static [ExerciseMode] {
        match self {
            Subject::Typing => &ExerciseMode::ALL[..13],
            Subject::Translation => &ExerciseMode::ALL[13..16],
            Subject::Hanzi => &ExerciseMode::ALL[16..17],
            Subject::Penmanship => &ExerciseMode::ALL[17..],
        }
    }
}

/// How much the background shows, see [`crate::background`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BackgroundLevel {
    Off,
    #[default]
    Subtle,
    Lively,
}

impl BackgroundLevel {
    pub const ALL: [BackgroundLevel; 3] = [BackgroundLevel::Off, BackgroundLevel::Subtle, BackgroundLevel::Lively];

    pub fn name(self) -> &'static str {
        match self {
            BackgroundLevel::Off => "Off",
            BackgroundLevel::Subtle => "Subtle",
            BackgroundLevel::Lively => "Lively",
        }
    }

    /// The opacity of the lines, relative to the lively one.
    pub fn strength(self) -> f32 {
        match self {
            BackgroundLevel::Off => 0.0,
            BackgroundLevel::Subtle => 0.4,
            BackgroundLevel::Lively => 0.8,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct KeyStats {
    /// When the key was last typed, seconds since the UNIX epoch, for the warm-up.
    pub last: u64,
    /// Typed right on the first try.
    pub hits: u64,
    /// Typed wrong when this key was expected.
    pub misses: u64,
    /// The sum of the touch times of the hits, in seconds.
    pub total_time: f64,
}

impl KeyStats {
    pub fn accuracy(&self) -> f64 {
        let total = self.hits + self.misses;
        if total == 0 { 0.0 } else { 100.0 * self.hits as f64 / total as f64 }
    }

    pub fn average_time(&self) -> f64 {
        if self.hits == 0 { 0.0 } else { self.total_time / self.hits as f64 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    /// The seconds of typing, for the minutes of the day.
    #[serde(default)]
    pub elapsed: f64,
    pub mode: ExerciseMode,
    pub lesson: Option<usize>,
    pub accuracy: f64,
    pub velocity: f64,
    pub fluidness: f64,
    /// Seconds since the UNIX epoch.
    pub finished_at: u64,
    /// The hanzi: how close the strokes were to the target, in percent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quality: Option<f64>,
    /// The level it was played at, its grade follows it; Normal before the setting existed.
    #[serde(default, skip_serializing_if = "crate::difficulty::Difficulty::is_normal")]
    pub difficulty: crate::difficulty::Difficulty,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LayoutProgress {
    pub basic_lesson: usize,
    /// Per character, the key `" "` is the space.
    pub keys: BTreeMap<String, KeyStats>,
    /// The most accurate and then fastest keys, updated on every save.
    pub best_keys: Vec<String>,
    /// The keys with the most misses, updated on every save.
    pub most_missed: Vec<String>,
    /// Klavaro's accumulators, they drive the adaptability exercises.
    pub klavaro: Accuracy,
    pub sessions: Vec<Session>,
    /// The finger of the finger drill, 1 is the left pinky, 5 the thumbs, 9 the right pinky.
    pub finger: u8,
    /// Per chord of the shortcuts exercise, like `Ctrl+C`, the times to press it.
    pub shortcuts: BTreeMap<String, KeyStats>,
    /// The fastest Alt+Tab round trip, in seconds.
    pub alt_tab_best: Option<f64>,
    /// The last basic lesson open with the lessons locked: the ones passed and the next one.
    pub basic_unlocked: usize,
    /// The lesson of the layer course, 1 based, and the last one open.
    pub layer_lesson: usize,
    pub layer_unlocked: usize,
    /// The auto shift missed: a capital held too long by mistake, a capital not held enough.
    pub auto_shift_long: u64,
    pub auto_shift_short: u64,
    /// The version of the basic course the lesson numbers are of, see [`BASIC_COURSE`].
    #[serde(default)]
    pub basic_course: u8,
    /// The version of the layer course the lesson numbers are of, see [`LAYER_COURSE`].
    #[serde(default)]
    pub layer_course: u8,
}

/// The version of the layer course: 1 since each row of a layer comes a mirrored pair of keys
/// at a time (`crate::course::layer_lessons`), a lesson of version 0 being a whole row.
pub const LAYER_COURSE: u8 = 1;

/// The version of the basic course: 1 since Klavaro's lesson 40 became the lessons 40 to 42
/// (the shifted row with `% ^` new, then `- =`, then `_ +`), its lessons 41 to 43 are 43 to 45.
pub const BASIC_COURSE: u8 = 1;

impl LayoutProgress {
    /// The lesson numbers of an older basic course, in the lessons reached and the sessions.
    fn migrate_basic_course(&mut self) {
        if self.basic_course < 1 {
            let renumber = |lesson: usize| if lesson > 40 { lesson + 2 } else { lesson };
            self.basic_lesson = renumber(self.basic_lesson);
            self.basic_unlocked = renumber(self.basic_unlocked);
            for session in &mut self.sessions {
                if session.mode == ExerciseMode::Basic {
                    session.lesson = session.lesson.map(renumber);
                }
            }
        }
        self.basic_course = BASIC_COURSE;
    }

    /// The lesson numbers of the layer course of version 0, one lesson per row: the rows
    /// passed stay passed, the row reached starts at its first pair.
    pub fn migrate_layer_course(&mut self, layout: &crate::layout::Layout) {
        if self.layer_course < 1 {
            let lessons = crate::course::layer_lessons(layout);
            let mut parts: Vec<&str> = Vec::new();
            for l in &lessons {
                if !parts.contains(&l.part.as_str()) {
                    parts.push(&l.part);
                }
            }
            let part_of = |old: usize| parts.get(old.saturating_sub(1)).copied();
            let first = |old: usize| part_of(old).and_then(|p| lessons.iter().position(|l| l.part == p)).map_or(1, |i| i + 1);
            let last = |old: usize| part_of(old).and_then(|p| lessons.iter().rposition(|l| l.part == p)).map_or(1, |i| i + 1);
            self.layer_lesson = first(self.layer_lesson);
            self.layer_unlocked = first(self.layer_unlocked);
            for session in &mut self.sessions {
                if session.mode == ExerciseMode::Layers {
                    session.lesson = session.lesson.map(last);
                }
            }
        }
        self.layer_course = LAYER_COURSE;
    }
}

impl Default for LayoutProgress {
    fn default() -> Self {
        LayoutProgress {
            basic_lesson: 1,
            keys: BTreeMap::new(),
            best_keys: Vec::new(),
            most_missed: Vec::new(),
            klavaro: Accuracy::default(),
            sessions: Vec::new(),
            finger: 4,
            shortcuts: BTreeMap::new(),
            alt_tab_best: None,
            basic_unlocked: 1,
            layer_lesson: 1,
            layer_unlocked: 1,
            auto_shift_long: 0,
            auto_shift_short: 0,
            basic_course: BASIC_COURSE,
            layer_course: LAYER_COURSE,
        }
    }
}

impl LayoutProgress {
    pub fn key(&mut self, c: char) -> &mut KeyStats {
        self.keys.entry(c.to_string()).or_default()
    }

    pub fn update_rankings(&mut self) {
        let mut ranked: Vec<(&String, &KeyStats)> = self
            .keys
            .iter()
            .filter(|(_, s)| s.hits + s.misses >= MIN_TOUCHES_TO_RANK)
            .collect();
        ranked.sort_by(|a, b| {
            b.1.accuracy()
                .total_cmp(&a.1.accuracy())
                .then(a.1.average_time().total_cmp(&b.1.average_time()))
        });
        self.best_keys = ranked.iter().take(N_RANKED_KEYS).map(|(k, _)| (*k).clone()).collect();
        let mut missed: Vec<(&String, &KeyStats)> = self.keys.iter().filter(|(_, s)| s.misses > 0).collect();
        missed.sort_by(|a, b| b.1.misses.cmp(&a.1.misses).then(a.1.accuracy().total_cmp(&b.1.accuracy())));
        self.most_missed = missed.iter().take(N_RANKED_KEYS).map(|(k, _)| (*k).clone()).collect();
    }

    /// The accuracy of every finger with enough touches, from the per key statistics.
    pub fn finger_accuracy(&self, finger_of: impl Fn(char) -> Option<u8>) -> Vec<(u8, f64)> {
        let mut fingers: BTreeMap<u8, (u64, u64)> = BTreeMap::new();
        for (key, stats) in &self.keys {
            if let Some(finger) = key.chars().next().and_then(&finger_of) {
                let entry = fingers.entry(finger).or_default();
                entry.0 += stats.hits;
                entry.1 += stats.misses;
            }
        }
        fingers
            .into_iter()
            .filter(|(_, (hits, misses))| hits + misses >= MIN_TOUCHES_TO_RANK)
            .map(|(finger, (hits, misses))| (finger, 100.0 * hits as f64 / (hits + misses) as f64))
            .collect()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Resource)]
#[serde(default)]
pub struct Progress {
    pub theme: ThemeMode,
    pub layout: LayoutId,
    pub mode: ExerciseMode,
    /// The last exercise of the touch typing, to go back to it from the hanzi.
    pub typing_mode: ExerciseMode,
    /// The last exercise of the translation, to go back to it from the main menu.
    pub translation_mode: ExerciseMode,
    /// The toolbar shows when the pointer is near the top, always in the full screen (F11).
    pub auto_hide_toolbar: bool,
    /// The window opens in the full screen (F11 still leaves it).
    pub start_full_screen: bool,
    /// Shows the layer and modifier keys to hold for the characters of the other layers.
    pub layer_trainer: bool,
    /// The help was shown once, on the first start.
    pub help_seen: bool,
    pub background: BackgroundLevel,
    /// No drifting background, no sparks, shakes nor breathing keys.
    pub reduce_motion: bool,
    pub show_hands: bool,
    /// A click on every key typed, in the sound of a mechanical switch.
    pub key_clicks: bool,
    pub switch: crate::sounds::Switch,
    /// A bigger text to type, for the tired or weaker eyes.
    pub large_text: bool,
    /// The window is scaled to fit its size, see [`crate::zoom`].
    pub fit_window: bool,
    /// The zoom over the fit to the window, or over 100% without it.
    pub zoom_factor: f32,
    /// The pinyin of the hanzi words is typed on the nine keys of a phone.
    pub pinyin_keypad: bool,
    /// The words of the hanzi mode are spoken.
    pub sound: bool,
    /// A bell on a miss and chimes on the clean lines, see [`crate::sounds`].
    pub typing_sounds: bool,
    /// The hanzi are written with a brush: the next stroke shows where it presses and lifts,
    /// the ink is thick or thin with the pressure of a pen, else with the speed.
    pub brush: bool,
    pub hanzi: HanziProgress,
    pub penmanship: crate::penmanship::PenmanshipProgress,
    /// The `.keymap` file of ZMK imported, the layout "My ZMK keymap".
    pub custom_keymap: Option<String>,
    /// A lesson opens when the previous one is passed.
    pub lock_lessons: bool,
    /// The mode to go back to after the warm-up of a session.
    pub warmup_return: Option<ExerciseMode>,
    /// The minutes of practice of a day, for the streak.
    pub daily_goal_minutes: u32,
    /// For the phones: no keyboard, the finger tips at the bottom and the layer to hold.
    pub compact: bool,
    /// The keyboard and the hands folded down to a strip, the text takes their room.
    pub keyboard_collapsed: bool,
    /// The language of the words, the paragraphs, the quotes and the affirmations.
    pub language: crate::language::Language,
    /// The English of the Dutch texts under them, with the keyboard folded, see
    /// [`crate::translate`].
    pub translate: bool,
    /// The books folder, the book being read and the place in each book.
    pub books: crate::books::BooksProgress,
    /// The text pasted for the exercise "Your text" and its part being typed, 0 based.
    pub pasted_text: String,
    pub pasted_part: usize,
    /// A wrong key moves on and is fixed with Backspace (the motion to learn on a Corne);
    /// off, the cursor waits on the missed key.
    pub fix_with_backspace: bool,
    /// Draws on the discrete GPU instead of the integrated one, from the next start. Off, a laptop's
    /// battery lasts longer.
    pub discrete_gpu: bool,
    /// The requirements of the exercises, see [`crate::difficulty`].
    pub difficulty: crate::difficulty::Difficulty,
    /// The games of Survivor, the longest of each, see [`crate::survivor`].
    pub survivor: Vec<crate::survivor::Record>,
    /// The guitar mode, see [`crate::guitar`]: its settings and its progress, `None` before the
    /// first save (the files of the old guitar-exercises app are read then).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guitar_settings: Option<crate::guitar::settings::Settings>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guitar: Option<crate::guitar::progress::Progress>,
    /// The guitar was the last subject opened from the main menu: the menu starts on its card.
    pub last_guitar: bool,
    pub layouts: BTreeMap<String, LayoutProgress>,
    /// The basic lesson whose drill was just passed: its real words come next, see
    /// [`crate::game::basic_words`]. Not saved, a new start begins with the next drill.
    #[serde(skip)]
    pub words_of: Option<usize>,
}

/// The progress of the hanzi mode, whatever the keyboard.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HanziProgress {
    /// The level of Claudralingo, 0 based, see [`crate::hanzi::data::Level`].
    pub level: usize,
    /// The word of the level being learned.
    pub word: usize,
    pub words: BTreeMap<String, HanziWordStats>,
    /// The levels done, with their misses.
    pub levels_done: BTreeMap<usize, u32>,
    /// The weak words are reviewed instead of the level, see [`crate::hanzi::weak_words`].
    pub review: bool,
    /// The writes of a new word, 0 for the automatic count (ten, fewer as the words learned
    /// grow), see [`crate::hanzi::n_writes`].
    pub writes: u32,
    /// The words of the review, picked when it starts, and the one being written.
    pub review_words: Vec<String>,
    pub review_word: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HanziWordStats {
    pub practiced: u32,
    /// The strokes written right and the misses.
    pub strokes: u32,
    pub misses: u32,
    pub pinyin_misses: u32,
    /// The strokes shown after the misses or with Hint: a penalty, the word is weak.
    pub glimpses: u32,
    /// How weak the word is: a glimpse adds to it, a review without help takes one away.
    pub weak: u32,
    /// The accuracy of the strokes written, in percent, summed, and their number.
    pub quality_sum: f64,
    pub quality_n: u32,
}

impl HanziWordStats {
    /// The mean accuracy of the strokes, in percent.
    pub fn quality(&self) -> Option<f64> {
        (self.quality_n > 0).then(|| self.quality_sum / self.quality_n as f64)
    }
}

impl Default for Progress {
    fn default() -> Self {
        Progress {
            guitar_settings: None,
            guitar: None,
            last_guitar: false,
            theme: ThemeMode::default(),
            layout: LayoutId::default(),
            mode: ExerciseMode::default(),
            typing_mode: ExerciseMode::default(),
            translation_mode: ExerciseMode::Book,
            auto_hide_toolbar: false,
            start_full_screen: false,
            layer_trainer: true,
            help_seen: false,
            background: BackgroundLevel::default(),
            reduce_motion: false,
            show_hands: true,
            key_clicks: false,
            switch: crate::sounds::Switch::default(),
            large_text: false,
            fit_window: true,
            zoom_factor: 1.0,
            pinyin_keypad: false,
            sound: true,
            typing_sounds: false,
            pasted_text: String::new(),
            pasted_part: 0,
            brush: true,
            hanzi: HanziProgress::default(),
            penmanship: Default::default(),
            custom_keymap: None,
            lock_lessons: true,
            warmup_return: None,
            daily_goal_minutes: 10,
            compact: cfg!(any(target_os = "android", target_os = "ios")),
            keyboard_collapsed: false,
            language: crate::language::Language::English,
            books: Default::default(),
            translate: false,
            fix_with_backspace: true,
            discrete_gpu: false,
            difficulty: crate::difficulty::Difficulty::Normal,
            survivor: Vec::new(),
            layouts: BTreeMap::new(),
            words_of: None,
        }
    }
}

/// The folder of the saves, on the platforms with files.
#[cfg(not(target_arch = "wasm32"))]
pub fn config_dir() -> Option<std::path::PathBuf> {
    storage::config_dir()
}

impl Progress {
    pub fn current(&mut self) -> &mut LayoutProgress {
        self.layouts.entry(self.layout.key().to_string()).or_default()
    }

    pub fn load() -> Self {
        // An unreadable file is set aside, not overwritten by the next save (see `crate::saves`).
        let mut progress: Progress = storage::load().unwrap_or_default();
        crate::layout::set_custom_keymap(progress.custom_keymap.clone());
        for (key, layout) in progress.layouts.iter_mut() {
            layout.klavaro.sanitize();
            layout.migrate_basic_course();
            if let Some(id) = crate::layout::LayoutId::ALL.iter().find(|id| id.key() == key) {
                layout.migrate_layer_course(&id.build());
            }
            // The lessons reached before the locks are open.
            layout.basic_unlocked = layout.basic_unlocked.max(layout.basic_lesson);
            layout.layer_unlocked = layout.layer_unlocked.max(layout.layer_lesson);
        }
        crate::difficulty::set_current(progress.difficulty);
        progress
    }

    pub fn save(&mut self) {
        for layout in self.layouts.values_mut() {
            layout.update_rankings();
            layout.klavaro.sort();
            layout.klavaro.prune();
            let excess = layout.sessions.len().saturating_sub(MAX_SESSIONS);
            layout.sessions.drain(..excess);
        }
        // Compact in the browser storage, readable in the file.
        #[cfg(target_arch = "wasm32")]
        let json = serde_json::to_string(self);
        #[cfg(not(target_arch = "wasm32"))]
        let json = serde_json::to_string_pretty(self);
        match json {
            Ok(json) => storage::write(&json),
            Err(err) => error!("Unable to serialize the progress: {err}"),
        }
    }
}

pub fn now_unix_seconds() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (js_sys::Date::now() / 1000.0) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default()
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod storage {
    use std::path::PathBuf;

    use bevy::prelude::*;

    pub fn config_dir() -> Option<PathBuf> {
        // The private storage of the app.
        #[cfg(target_os = "android")]
        {
            return bevy::android::ANDROID_APP.get().and_then(|app| app.internal_data_path());
        }
        #[cfg(target_os = "ios")]
        {
            return std::env::var_os("HOME").map(|home| PathBuf::from(home).join("Library/Application Support/claudralingo"));
        }
        // `%APPDATA%\claudralingo` on Windows, where HOME is not set.
        #[cfg(windows)]
        {
            return std::env::var_os("APPDATA").map(|appdata| PathBuf::from(appdata).join("claudralingo"));
        }
        #[allow(unreachable_code)]
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("claudralingo"))
    }

    pub fn load() -> Option<super::Progress> {
        crate::saves::load(&config_dir()?.join("progress.json"))
    }

    pub fn write(json: &str) {
        let Some(dir) = config_dir() else {
            warn!("No HOME, the progress is not saved");
            return;
        };
        let path = dir.join("progress.json");
        // A daily backup, then a temporary file renamed over the old one.
        if let Err(err) = crate::saves::write(&path, json) {
            error!("Unable to save the progress to {}: {err}", path.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod storage {
    const KEY: &str = "claudralingo.progress";

    fn local_storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    pub fn load() -> Option<super::Progress> {
        let storage = local_storage()?;
        let json = storage.get_item(KEY).ok().flatten()?;
        match serde_json::from_str(&json) {
            Ok(progress) => Some(progress),
            Err(err) => {
                // Kept under another key, the next save does not overwrite it.
                let aside = format!("{KEY}.unreadable-{}", super::now_unix_seconds());
                let _ = storage.set_item(&aside, &json);
                let _ = storage.remove_item(KEY);
                log::error!("The saved progress is unreadable ({err}), kept as {aside}");
                None
            }
        }
    }

    pub fn write(json: &str) {
        if let Some(storage) = local_storage() {
            let _ = storage.set_item(KEY, json);
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_layer_lesson_of_a_whole_row_becomes_its_pairs() {
        let layout = crate::layout::LayoutId::Corne36.build();
        // Version 0: 1 Lower top row passed, 2 Raise home row open.
        let json = r#"{"layer_lesson":2,"layer_unlocked":2,"sessions":[
            {"mode":"Layers","lesson":1,"accuracy":96.0,"velocity":20.0,"fluidness":2.0,"finished_at":1}]}"#;
        let mut progress: LayoutProgress = serde_json::from_str(json).unwrap();
        progress.migrate_layer_course(&layout);
        let lessons = crate::course::layer_lessons(&layout);
        let name = |n: usize| lessons[n - 1].name.as_str();
        assert_eq!(name(progress.layer_lesson), "Raise home row: pinkies");
        assert_eq!(progress.layer_unlocked, progress.layer_lesson);
        assert_eq!(name(progress.sessions[0].lesson.unwrap()), "Lower top row: + index fingers, inner column");
        // Once only, and not for a new progress.
        progress.migrate_layer_course(&layout);
        assert_eq!(name(progress.layer_lesson), "Raise home row: pinkies");
        let mut fresh = LayoutProgress { layer_lesson: 3, ..LayoutProgress::default() };
        fresh.migrate_layer_course(&layout);
        assert_eq!(fresh.layer_lesson, 3);
    }

    #[test]
    fn the_lessons_after_40_move_by_two() {
        let json = r#"{"basic_lesson":41,"basic_unlocked":43,"sessions":[
            {"mode":"Basic","lesson":40,"accuracy":96.0,"velocity":20.0,"fluidness":2.0,"finished_at":1},
            {"mode":"Basic","lesson":42,"accuracy":96.0,"velocity":20.0,"fluidness":2.0,"finished_at":2},
            {"mode":"Book","lesson":null,"accuracy":96.0,"velocity":20.0,"fluidness":2.0,"finished_at":3}]}"#;
        let mut layout: LayoutProgress = serde_json::from_str(json).unwrap();
        layout.migrate_basic_course();
        assert_eq!((layout.basic_lesson, layout.basic_unlocked), (43, 45));
        let lessons: Vec<Option<usize>> = layout.sessions.iter().map(|s| s.lesson).collect();
        assert_eq!(lessons, [Some(40), Some(44), None]);
        // Once only, and not for a new progress.
        layout.migrate_basic_course();
        assert_eq!(layout.basic_lesson, 43);
        let mut fresh = LayoutProgress { basic_lesson: 42, ..LayoutProgress::default() };
        fresh.migrate_basic_course();
        assert_eq!(fresh.basic_lesson, 42);
    }

    use super::*;

    #[test]
    fn rankings() {
        let mut p = LayoutProgress::default();
        *p.key('a') = KeyStats { hits: 30, misses: 0, total_time: 6.0, last: 0 };
        *p.key('s') = KeyStats { hits: 30, misses: 0, total_time: 3.0, last: 0 };
        *p.key('d') = KeyStats { hits: 20, misses: 10, total_time: 3.0, last: 0 };
        *p.key('f') = KeyStats { hits: 1, misses: 1, total_time: 3.0, last: 0 };
        p.update_rankings();
        assert_eq!(p.best_keys, vec!["s", "a", "d"]);
        assert_eq!(p.most_missed, vec!["d", "f"]);
    }

    #[test]
    fn round_trip() {
        let mut progress = Progress::default();
        progress.current().key('x').misses = 3;
        let json = serde_json::to_string(&progress).unwrap();
        let mut back: Progress = serde_json::from_str(&json).unwrap();
        assert_eq!(back.current().key('x').misses, 3);
        assert_eq!(back.theme, ThemeMode::Dark);
        assert!(back.layer_trainer);
        // The files saved before the settings existed, and with the ones gone since.
        let old: Progress = serde_json::from_str(r#"{"theme":"Light","layouts":{},"fade_legends":false,"show_keyboard":false}"#).unwrap();
        assert!(old.layer_trainer);
        assert_eq!(old.theme, ThemeMode::Light);
    }
}
