//! The exercise being typed: the keyboard input, the Klavaro tutor and the progress.
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardFocusLost, KeyboardInput};
use bevy::prelude::*;

use crate::klavaro::tutor::{Outcome, Query, Tutor};
use crate::klavaro::{self, BACKSPACE, KbdGrid, N_BASIC_LESSONS, UPSYM};
use crate::layout::{Chord, KeyName, Layout, Mods, Special, Target};
use crate::progress::{ExerciseMode, Progress, Session, now_unix_seconds};

/// The legends are hidden after this many correct touches in a row.
const FADE_TOUCHES: f32 = 20.0;
/// Without a touch for this long the next key is shown again.
const STUCK_SECONDS: f64 = 2.0;
/// The rows of a course exercise with a pause reveal, twice as late on each row; after them
/// only the keys not met yet in the exercise are revealed, the others are recalled.
const PATIENT_ROWS: usize = 3;
/// A key missed this many times in an exercise suggests the drill of its finger.
const SUGGEST_MISSES: u32 = 3;
/// The progress changed since this long is saved, the browser has no exit to save on.
const AUTOSAVE_SECONDS: f64 = 5.0;
/// A finger below this accuracy suggests its drill.
const SUGGEST_ACCURACY: f64 = 92.0;
/// Without a key for this long the exercise pauses: the clock stops, the screen frosts over and
/// Enter goes on.
pub const PAUSE_AFTER: f64 = 10.0;

/// Why a finger drill is suggested at the end of an exercise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reason {
    /// The most missed key of the exercise and its misses.
    Missed { key: char, times: u32 },
    /// The weakest finger over all the touches, its accuracy.
    Weakest { accuracy: f64 },
}

/// The finger drill suggested at the end of an exercise.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Suggestion {
    pub finger: u8,
    pub reason: Reason,
}

/// The keyboard grid of the basic lessons.
#[derive(Resource)]
pub struct Grid(pub KbdGrid);

#[derive(Resource)]
pub struct ActiveLayout(pub Layout);

#[derive(Resource)]
pub struct Exercise {
    /// Different for every generated exercise.
    pub id: u64,
    pub tutor: Tutor,
    pub mode: ExerciseMode,
    pub lesson: usize,
    pub finger: u8,
    pub char_set: Vec<char>,
    /// The misses of this exercise per expected character.
    pub misses: BTreeMap<char, u32>,
    /// The notes of the summary at the end of the exercise: the keys to focus on, a session not logged.
    pub message: String,
    /// "New record!", faster than the best time of the lesson, see [`record_line`].
    pub record: Option<String>,
    /// The finger drill suggested at the end, with the reason.
    pub suggestion: Option<Suggestion>,
    /// The real words of a basic lesson, after its drill was passed: typed for the practice, they
    /// do not hold the course back, see [`Progress::words_of`].
    pub words: bool,
    /// No key for [`PAUSE_AFTER`]: the clock waits for Enter.
    pub paused: bool,
    /// The most missed characters of a failed exercise, red on the keyboard until the next one.
    pub review: Vec<char>,
    /// The words per minute, the accuracy and the fluidness against the last time of the same
    /// lesson, the differences.
    pub trend: Option<[f64; 3]>,
    /// A part of a book in English typed in the language of the settings, its English shown
    /// under it, see [`crate::translate::reverse_part`].
    pub reverse: Option<crate::translate::Reverse>,
}

/// The accuracy to pass an exercise at the difficulty in play, see [`goal_at`].
pub fn goal(mode: ExerciseMode) -> f64 {
    goal_at(mode, crate::difficulty::current())
}

/// The accuracy to pass an exercise at a difficulty: Klavaro's goals on Normal (the basic
/// course unlocks the next lesson at 95%), scaled by [`crate::difficulty::Difficulty::accuracy`].
pub fn goal_at(mode: ExerciseMode, difficulty: crate::difficulty::Difficulty) -> f64 {
    difficulty.accuracy(normal_goal(mode))
}

/// The accuracy to pass an exercise on Normal.
fn normal_goal(mode: ExerciseMode) -> f64 {
    match mode {
        ExerciseMode::Basic | ExerciseMode::Layers | ExerciseMode::Review => klavaro::basic::GOAL_ACCURACY,
        ExerciseMode::Adaptability => 98.0,
        ExerciseMode::Velocity => 95.0,
        ExerciseMode::Fluidness => 97.0,
        ExerciseMode::Quotes | ExerciseMode::Affirmations | ExerciseMode::Custom | ExerciseMode::Book | ExerciseMode::Words | ExerciseMode::Sentences => 95.0,
        ExerciseMode::Fingers | ExerciseMode::BounceLeft | ExerciseMode::BounceRight => crate::drills::GOAL_ACCURACY,
        ExerciseMode::Shortcuts => 100.0,
        // The strokes right on the first try, a glimpse counts as two misses.
        ExerciseMode::Hanzi => 95.0,
        ExerciseMode::Penmanship => 75.0,
    }
}

/// The words per minute of the first basic lesson at Legendary; the last one asks for the
/// average typist, [`crate::history::AVERAGE_WPM`].
pub const FIRST_LESSON_WPM: f64 = 20.0;
/// The layer lessons, the symbols and the numbers, slower to reach: from the first lesson's
/// speed up to this one, 2 wpm more a lesson.
pub const LAYER_LESSONS_WPM: f64 = 40.0;
/// The finger drills and the warm-up, a few keys: one speed.
pub const DRILL_WPM: f64 = 30.0;

/// The words per minute of a Legendary grade, the green line of the speed chart: it grows with
/// the lessons of the courses, from [`FIRST_LESSON_WPM`] to the average typist at the last basic
/// lesson; the exercises of real text ask for the average typist. The shortcuts, the hanzi and
/// the penmanship are not timed.
pub fn speed_goal(mode: ExerciseMode, lesson: Option<usize>) -> Option<f64> {
    speed_goal_at(mode, lesson, crate::difficulty::current())
}

/// [`speed_goal`] at a difficulty, scaled by [`crate::difficulty::Difficulty::speed`].
pub fn speed_goal_at(mode: ExerciseMode, lesson: Option<usize>, difficulty: crate::difficulty::Difficulty) -> Option<f64> {
    let average = crate::history::AVERAGE_WPM;
    let nth = lesson.unwrap_or(1).max(1) as f64 - 1.0;
    let wpm = match mode {
        ExerciseMode::Basic => FIRST_LESSON_WPM + (average - FIRST_LESSON_WPM) * nth / (klavaro::N_BASIC_LESSONS - 1) as f64,
        ExerciseMode::Layers => (FIRST_LESSON_WPM + 2.0 * nth).min(LAYER_LESSONS_WPM),
        ExerciseMode::Fingers | ExerciseMode::BounceLeft | ExerciseMode::BounceRight | ExerciseMode::Review => DRILL_WPM,
        _ if mode.is_typing() => average,
        _ => return None,
    };
    Some(difficulty.speed(wpm).round())
}

/// The keys shown in red after a failed exercise.
const N_REVIEW: usize = 4;

/// What to press next and how much help to show on the keyboard.
#[derive(Resource)]
pub struct Coach {
    pub target: Option<Target>,
    /// 1 shows all the legends, 0 hides them.
    pub fade: f32,
    /// The next key is shown after an error or a pause, until it is typed.
    pub reveal: bool,
    pub fade_legends: bool,
    pub layer_trainer: bool,
    /// The plan of every target is shown, for the shortcuts.
    pub always_show: bool,
    /// The most the legends show in this lesson, lower as its grade rises: 1 before it is
    /// passed, 0 once it is Legendary, the keys typed still light up. See [`legend_cap`].
    pub legend_cap: f32,
    pub last_touch: f64,
    /// A word of advice over the text, until the time given.
    pub flash: Option<(String, f64)>,
    /// The advice is about the auto shift: the badge shows the arrow of the shift key.
    pub flash_shift: bool,
    /// The layer of a lesson of the layer course: its characters are shown there, when another
    /// layer types them too.
    pub layer: Option<u8>,
}

impl Coach {
    /// How to type the next key: on the layer shown, or of the lesson, when it is there.
    pub fn plan(&self, layout: &Layout, shown: Option<u8>) -> Option<crate::layout::Plan> {
        let target = self.target?;
        shown.or(self.layer).and_then(|layer| layout.plan_on(target, layer)).or_else(|| layout.plan(target))
    }

    /// The key of a character, on the layer of the lesson first.
    pub fn key_of(&self, layout: &Layout, c: char) -> Option<usize> {
        self.layer.and_then(|layer| layout.locate_on(c, layer)).or_else(|| layout.locate(c)).map(|l| l.key)
    }

    fn reset(&mut self, now: f64) {
        self.fade = 1.0;
        self.reveal = false;
        self.last_touch = now;
    }

    pub fn touched(&mut self, ok: bool, now: f64) {
        self.last_touch = now;
        if ok {
            self.reveal = false;
            self.fade = (self.fade - 1.0 / FADE_TOUCHES).max(0.0);
        } else {
            self.reveal = true;
            self.fade = (self.fade + 0.1).min(1.0);
        }
        if !self.fade_legends {
            self.fade = 1.0;
        }
    }
}

/// The modifiers held, followed through the key events.
#[derive(Resource, Default, Debug, Clone, Copy)]
pub struct Modifiers {
    pub mods: Mods,
    /// Alt was held, or pressed a moment before, when the window lost the keyboard focus: an
    /// Alt+Tab.
    pub alt_at_focus_loss: bool,
    /// When Alt was last pressed. X11 sends the release of the keys held as the window loses
    /// the focus, before the focus event: Alt looks released at the moment of an Alt+Tab.
    pub alt_pressed_at: Option<bevy::platform::time::Instant>,
}

/// An Alt pressed this long before the focus goes away makes an Alt+Tab.
const ALT_TAB_SECONDS: f32 = 3.0;

impl Modifiers {
    /// The focus going away now is an Alt+Tab: Alt is held, was held at the focus loss, or was
    /// pressed a moment ago (the release X11 sends with the focus loss).
    pub fn alt_tab(&self) -> bool {
        self.alt_at_focus_loss || self.mods.alt || self.alt_pressed_at.is_some_and(|at| at.elapsed().as_secs_f32() < ALT_TAB_SECONDS)
    }
}

/// A key press, with the modifiers held at that moment.
#[derive(Message, Debug, Clone, Copy)]
pub struct KeyPressed {
    /// The character Klavaro receives, `None` for the keys it ignores.
    pub typed: Option<char>,
    /// The key with its modifiers, `None` for the modifiers themselves.
    pub chord: Option<Chord>,
    /// An arrow without modifier, held down too: the books move along the text with them.
    pub arrow: Option<Special>,
}

/// When the last key, click or touch came, in the seconds of `Time<Real>`: the hints of the
/// keys to go on with appear after a pause, see [`crate::ui`].
#[derive(Resource, Default)]
pub struct LastInput(pub f64);

impl LastInput {
    /// The seconds without a key, a click or a touch.
    pub fn idle(&self, time: &Time<Real>) -> f64 {
        time.elapsed_secs_f64() - self.0
    }
}

fn note_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<bevy::input::touch::Touches>,
    time: Res<Time<Real>>,
    mut last: ResMut<LastInput>,
) {
    if keys.get_just_pressed().next().is_some() || mouse.get_just_pressed().next().is_some() || touches.iter_just_pressed().next().is_some() {
        last.0 = time.elapsed_secs_f64();
    }
}

/// The typing and the new exercises, the views run after them.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub struct GameSystems;

/// Asks for a new exercise of the current mode and lesson.
#[derive(Message, Default)]
pub struct NewExercise;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchResult {
    Ok,
    Wrong,
    Other,
}

/// A processed touch, for the animations, with the indices of the keys in the layout.
#[derive(Message, Debug, Clone, Copy)]
pub struct Touched {
    pub pressed: Option<usize>,
    pub expected: Option<usize>,
    pub result: TouchResult,
    /// Shakes the wrong character of the text.
    pub shake: bool,
    /// A wrong key typed on after a miss, while the slip waits for its fix: it knocks, the bell
    /// is for the first one.
    pub stray: bool,
}

pub struct GamePlugin;

impl Plugin for GamePlugin {
    fn build(&self, app: &mut App) {
        let mut progress = Progress::load();
        let layout = progress.layout.build();
        let grid = layout.klavaro_grid();
        let exercise = generate(&grid, &layout, &mut progress);
        let coach = Coach {
            target: None,
            fade: 1.0,
            reveal: false,
            fade_legends: true,
            layer_trainer: progress.layer_trainer,
            always_show: false,
            legend_cap: 1.0,
            flash: None,
            flash_shift: false,
            layer: None,
            last_touch: 0.0,
        };
        app.insert_resource(exercise)
            .insert_resource(coach)
            .insert_resource(progress.theme)
            .insert_resource(bevy::feathers::theme::UiTheme(crate::theme::props(progress.theme)))
            .insert_resource(crate::shortcuts::Drill::new(&layout))
            .insert_resource(progress)
            .insert_resource(Grid(grid))
            .insert_resource(ActiveLayout(layout))
            .init_resource::<Modifiers>()
            .init_resource::<LastInput>()
            .add_message::<NewExercise>()
            .add_message::<Touched>()
            .add_message::<KeyPressed>()
            .add_systems(
                Update,
                (
                    note_input,
                    read_keys,
                    crate::keyboard::on_screen_keys,
                    handle_typing,
                    crate::shortcuts::handle_shortcuts,
                    new_exercise.run_if(on_message::<NewExercise>),
                    pause_when_idle,
                    update_coach,
                )
                    .chain()
                    .in_set(GameSystems),
            )
            .add_systems(Last, (autosave, save_on_exit.run_if(on_message::<AppExit>)));
    }
}

/// Generates the text of an exercise, as Klavaro does for each kind of exercise.
pub fn generate(grid: &KbdGrid, layout: &Layout, progress: &mut Progress) -> Exercise {
    let mode = progress.mode;
    let lesson = progress.current().basic_lesson.clamp(1, N_BASIC_LESSONS);
    let finger = progress.current().finger.clamp(1, 9);
    let char_set = klavaro::basic::lesson_char_set(lesson, grid);
    let mut lesson = lesson;
    let mut char_set = char_set;
    let mut words = false;
    let mut reverse = None;
    if mode != ExerciseMode::Basic {
        progress.words_of = None;
    }
    let text = match mode {
        // The drill; once it is passed, the real words of the lesson on their own.
        ExerciseMode::Basic => match progress.words_of.and_then(|l| basic_words(grid, l, progress.language).map(|w| (l, w))) {
            Some((of, text)) => {
                words = true;
                lesson = of;
                char_set = klavaro::basic::lesson_char_set(of, grid);
                text
            }
            None => {
                progress.words_of = None;
                let recent = if lesson > 1 { klavaro::basic::new_chars(lesson - 1, grid) } else { Vec::new() };
                let drill = klavaro::basic::draw_mixed(&char_set, &klavaro::basic::new_chars(lesson, grid), &recent);
                crate::drills::fit_to_stamina(&drill, layout)
            }
        },
        ExerciseMode::Layers => {
            let lessons = crate::course::layer_lessons(layout);
            let current = progress.current();
            current.layer_lesson = current.layer_lesson.clamp(1, lessons.len().max(1));
            lesson = current.layer_lesson;
            let step = lessons.get(lesson - 1);
            char_set = step.map(|l| l.chars.clone()).unwrap_or_default();
            let (new, recent) = step.map(|l| (l.new.clone(), l.recent.clone())).unwrap_or_default();
            crate::drills::fit_to_stamina(&klavaro::basic::draw_mixed(&char_set, &new, &recent), layout)
        }
        ExerciseMode::Review => {
            let weak = crate::course::weak_keys(progress.current(), crate::progress::now_unix_seconds(), 6);
            if weak.len() >= 2 {
                char_set = weak;
            }
            crate::drills::fit_to_stamina(&klavaro::basic::draw_lesson(&char_set, &[]), layout)
        }
        ExerciseMode::Adaptability => {
            let accuracy = &progress.current().klavaro;
            klavaro::adaptability::draw_random_pattern(grid, accuracy, accuracy.needs_special_practice())
        }
        ExerciseMode::Velocity => klavaro::velocity::draw_random_words(progress.language),
        ExerciseMode::Fluidness => klavaro::fluidness::draw_random_paragraphs(progress.language),
        ExerciseMode::Quotes => crate::quotes::draw_quotes(progress.language),
        ExerciseMode::Affirmations => crate::quotes::draw_affirmations(progress.language),
        ExerciseMode::Custom => {
            let lines = crate::pasted::lines(&progress.pasted_text, |c| layout.locate(c).is_some());
            if lines.is_empty() {
                format!("copy a text then click paste text to type it here{UPSYM}\n")
            } else {
                let parts = crate::pasted::parts(&lines);
                progress.pasted_part %= parts;
                lesson = progress.pasted_part + 1;
                crate::pasted::part(&lines, progress.pasted_part)
            }
        }
        ExerciseMode::Book => match crate::books::current_part(&progress.books, &|c| layout.locate(c).is_some()) {
            Ok((book, part)) => match crate::translate::reverse_target(progress, &book) {
                Some(to) => {
                    let typeable = |c: char| layout.locate(c).is_some();
                    let next = part.next.and_then(|place| crate::books::part(&book, place, &typeable));
                    let (text, r) = crate::translate::reverse_part(to, &part.text, next.as_ref().map(|n| n.text.as_str()), &typeable);
                    reverse = Some(r);
                    text
                }
                None => part.text,
            },
            Err(message) => format!("{message}{UPSYM}\n"),
        },
        ExerciseMode::Words => crate::vocab::draw_drill(&|c| layout.locate(c).is_some()),
        ExerciseMode::Sentences => crate::vocab::draw_sentence(&|c| layout.locate(c).is_some()),
        ExerciseMode::Fingers => crate::drills::draw_finger_drill(layout, finger),
        ExerciseMode::BounceLeft => crate::drills::draw_bounce(layout, true),
        ExerciseMode::BounceRight => crate::drills::draw_bounce(layout, false),
        // The shortcuts have their own tasks, see `crate::shortcuts`.
        // The shortcuts and the hanzi have their own exercises.
        ExerciseMode::Shortcuts | ExerciseMode::Hanzi | ExerciseMode::Penmanship => String::new(),
    };
    static NEXT_ID: AtomicU64 = AtomicU64::new(0);
    Exercise {
        id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
        tutor: {
            let mut tutor = Tutor::new(&text);
            tutor.stop_on_error = !progress.fix_with_backspace;
            tutor
        },
        mode,
        lesson,
        finger,
        char_set,
        misses: BTreeMap::new(),
        message: String::new(),
        record: None,
        suggestion: None,
        review: Vec::new(),
        trend: None,
        words,
        paused: false,
        reverse,
    }
}

/// The real words of a basic lesson: the keys learned up to it, each word with a key new in the
/// lesson (or of the lesson, for the reviews), `None` when they make too few words.
pub fn basic_words(grid: &KbdGrid, lesson: usize, language: crate::language::Language) -> Option<String> {
    let char_set = klavaro::basic::lesson_char_set(lesson, grid);
    let learned = crate::course::learned_chars(grid, lesson);
    let before = crate::course::learned_chars(grid, lesson - 1);
    let new: Vec<char> = char_set.iter().copied().filter(|c| !before.contains(c)).collect();
    let focus = if new.is_empty() { &char_set } else { &new };
    crate::course::word_lines(language, &learned, focus, 2)
}

/// The most the legends show in a lesson of a grade: they fade more as the grade rises and are
/// gone once it is Legendary.
pub fn legend_cap(grade: Option<crate::lessons::Grade>) -> f32 {
    use crate::lessons::Grade;
    match grade {
        None => 1.0,
        Some(Grade::Good) => 0.6,
        Some(Grade::Great) => 0.3,
        Some(Grade::Legendary) => 0.0,
    }
}

/// The best grade of the lesson of an exercise, from the sessions; the exercises without
/// lessons take their best session.
fn lesson_grade(progress: &Progress, exercise: &Exercise) -> Option<crate::lessons::Grade> {
    let key = match exercise.mode {
        _ if exercise.words => return None,
        ExerciseMode::Basic | ExerciseMode::Layers => Some(exercise.lesson),
        ExerciseMode::Fingers => Some(exercise.finger as usize),
        _ => None,
    };
    let sessions = progress.layouts.get(progress.layout.key())?.sessions.iter();
    crate::lessons::best_grade(sessions.filter(|s| s.lesson == key), exercise.mode)
}

/// The keys of a warm-up, at least three with enough touches.
pub fn warmup_keys(progress: &mut Progress) -> Vec<char> {
    let keys = crate::course::weak_keys(progress.current(), crate::progress::now_unix_seconds(), 6);
    if keys.len() >= 3 { keys } else { Vec::new() }
}

/// The warm-up on the weak keys, then the mode of the session again.
pub fn start_warmup(progress: &mut Progress) {
    if progress.mode != ExerciseMode::Review {
        progress.warmup_return = Some(progress.mode);
    }
    progress.mode = ExerciseMode::Review;
}

fn new_exercise(
    mut exercise: ResMut<Exercise>,
    mut progress: ResMut<Progress>,
    mut grid: ResMut<Grid>,
    layout: Res<ActiveLayout>,
    mut drill: ResMut<crate::shortcuts::Drill>,
    mut coach: ResMut<Coach>,
    time: Res<Time<Real>>,
) {
    // After the warm-up, the mode of the session.
    if exercise.mode == ExerciseMode::Review
        && exercise.tutor.query == Query::End
        && let Some(mode) = progress.warmup_return.take()
    {
        progress.mode = mode;
    }
    if layout.is_changed() {
        grid.0 = layout.0.klavaro_grid();
    }
    *exercise = generate(&grid.0, &layout.0, &mut progress);
    *drill = crate::shortcuts::Drill::new(&layout.0);
    coach.reset(time.elapsed_secs_f64());
    coach.legend_cap = legend_cap(lesson_grade(&progress, &exercise));
}

fn is_modifier(key: &Key) -> Option<Special> {
    match key {
        Key::Control => Some(Special::Ctrl),
        Key::Alt => Some(Special::Alt),
        Key::Shift => Some(Special::Shift),
        Key::Super | Key::Meta => Some(Special::Super),
        _ => None,
    }
}

fn named_key(key: &Key) -> Option<Special> {
    Some(match key {
        Key::Escape => Special::Escape,
        Key::Tab => Special::Tab,
        Key::Enter => Special::Enter,
        Key::Space => Special::Space,
        Key::Backspace => Special::Backspace,
        Key::Delete => Special::Delete,
        Key::Insert => Special::Insert,
        Key::ArrowLeft => Special::Left,
        Key::ArrowRight => Special::Right,
        Key::ArrowUp => Special::Up,
        Key::ArrowDown => Special::Down,
        Key::Home => Special::Home,
        Key::End => Special::End,
        Key::PageUp => Special::PageUp,
        Key::PageDown => Special::PageDown,
        _ => return None,
    })
}

/// The chord of a key press: the shift of the characters is part of the character, unless Ctrl,
/// Alt or Super are held too.
fn chord(event: &KeyboardInput, mods: Mods) -> Option<Chord> {
    if let Some(special) = named_key(&event.logical_key) {
        return Some(Chord::new(mods, KeyName::Special(special)));
    }
    let c = match &event.logical_key {
        Key::Character(s) => s.chars().next()?,
        _ => event.text.as_ref()?.chars().next().filter(|c| !c.is_control())?,
    };
    if mods.ctrl || mods.alt || mods.super_key {
        Some(Chord::new(mods, KeyName::Char(c.to_ascii_lowercase())))
    } else {
        Some(Chord::char(c))
    }
}

/// The character Klavaro would receive for a key press, `None` for the keys to ignore.
fn typed_char(event: &KeyboardInput, mods: Mods) -> Option<char> {
    match &event.logical_key {
        // Ctrl+Backspace erased all the errors at once, F5 starts over instead.
        Key::Backspace if mods.ctrl => None,
        Key::Backspace => Some(BACKSPACE),
        _ if mods.ctrl || mods.alt || mods.super_key || event.repeat => None,
        Key::Enter => Some(UPSYM),
        Key::Space => Some(' '),
        _ => event
            .text
            .as_ref()
            .and_then(|text| text.chars().next())
            .filter(|c| !c.is_control()),
    }
}

/// The seconds after the last key before a key goes on from the end of an exercise: the keys
/// typed past the end, in full flow, do not skip it.
const CONTINUE_AFTER: f64 = 0.6;

/// At the end of an exercise any key goes on, not the ones of a shortcut (Alt+Tab, Ctrl+=), nor
/// the arrows that change the lesson. The keys without a chord, the function keys and a key held
/// down, do not get here.
pub fn continues(chord: Chord, last_touch: f64, now: f64) -> bool {
    let shortcut = chord.mods.ctrl || chord.mods.alt || chord.mods.super_key;
    // The arrows move in a book, PgUp PgDn scroll the words marked under the results.
    let arrow = matches!(chord.key, KeyName::Special(Special::Left | Special::Right | Special::PageUp | Special::PageDown));
    now - last_touch >= CONTINUE_AFTER && !shortcut && !arrow
}

/// Follows the modifiers through the key events, in their order, and sends the key presses.
fn read_keys(
    mut events: MessageReader<KeyboardInput>,
    mut focus_lost: MessageReader<KeyboardFocusLost>,
    mut modifiers: ResMut<Modifiers>,
    mut panel: ResMut<crate::ui::Panel>,
    progress: Res<Progress>,
    mut pressed: MessageWriter<KeyPressed>,
    mut zoom: MessageWriter<crate::zoom::Zoom>,
    mut new_exercise: MessageWriter<NewExercise>,
    mut navs: MessageWriter<crate::nav::Nav>,
    guitar_screen: Option<Res<State<crate::guitar::ui::Screen>>>,
    mut second_escape: ResMut<crate::home::SecondEscape>,
    time: Res<Time<Real>>,
) {
    // Enter pauses a guitar drill, it reads the key itself: not a choice of the menu.
    let drill_open = guitar_screen.is_some_and(|s| *s.get() == crate::guitar::ui::Screen::Drill);
    for event in events.read() {
        let down = event.state == ButtonState::Pressed;
        // Ctrl+= Ctrl+- Ctrl+0 zoom, as in the browsers, the browser itself zooms on the web.
        let mods = modifiers.mods;
        if mods.ctrl
            && !mods.alt
            && let Some(change) = crate::zoom::Zoom::of_key(&event.logical_key)
        {
            if down && !cfg!(target_arch = "wasm32") {
                zoom.write(change);
            }
            continue;
        }
        // The buttons of the guitar screens: the arrows and Enter, see `crate::nav`.
        if down
            && *panel == crate::ui::Panel::Guitar
            && !(drill_open && event.logical_key == Key::Enter)
            && let Some(nav) = crate::nav::Nav::of_key(&event.logical_key, event.repeat)
        {
            navs.write(nav);
            continue;
        }
        // A game of Survivor reads the keys itself, Esc pauses it; the guitar has its own screens.
        if matches!(*panel, crate::ui::Panel::Survivor | crate::ui::Panel::Guitar | crate::ui::Panel::Match) {
            continue;
        }
        // F1 opens and closes the help, Esc closes the help and the settings, they take the
        // other keys.
        let open = *panel != crate::ui::Panel::None;
        if down && event.logical_key == Key::F1 {
            panel.toggle(crate::ui::Panel::Help);
            continue;
        }
        // F5, as the circling arrow: the exercise, the word or the lesson again.
        if down && event.logical_key == Key::F5 {
            new_exercise.write_default();
            continue;
        }
        // Esc goes up a level: from the lesson list to the main menu, from an exercise to its
        // lesson list, but the shortcuts exercise asks for Esc itself. The other panels close
        // to where they came from.
        // An open menu of a select takes Esc for itself, the panel under it stays.
        if down && event.logical_key == Key::Escape && crate::ui::MENU_OPEN.load(std::sync::atomic::Ordering::Relaxed) {
            continue;
        }
        if down && event.logical_key == Key::Escape {
            use crate::ui::Panel;
            match *panel {
                Panel::Lessons => *panel = Panel::Home,
                // The top level, nothing above it.
                Panel::Home => {}
                // A second Esc leaves the lesson, the first one says so: one by mistake loses nothing.
                Panel::None if progress.mode != ExerciseMode::Shortcuts => {
                    if second_escape.pressed(time.elapsed_secs_f64(), "leave the lesson") {
                        *panel = Panel::Lessons;
                    }
                    // Not a key of the exercise.
                    continue;
                }
                Panel::None => {}
                _ => *panel = Panel::None,
            }
            if open || *panel != Panel::None {
                continue;
            }
        }
        // The main menu and the lesson list: the arrows move among the items, Enter opens one.
        if down
            && matches!(*panel, crate::ui::Panel::Home | crate::ui::Panel::Lessons)
            && let Some(nav) = crate::nav::Nav::of_key(&event.logical_key, event.repeat)
        {
            navs.write(nav);
            continue;
        }
        if open {
            continue;
        }
        // AltGr types the symbols of the international layouts, it is not a shortcut modifier.
        if event.logical_key == Key::AltGraph {
            continue;
        }
        if let Some(modifier) = is_modifier(&event.logical_key) {
            if down && modifier == Special::Alt {
                modifiers.alt_pressed_at = Some(bevy::platform::time::Instant::now());
            }
            let mods = &mut modifiers.mods;
            match modifier {
                Special::Ctrl => mods.ctrl = down,
                Special::Alt => mods.alt = down,
                Special::Shift => mods.shift = down,
                _ => mods.super_key = down,
            }
            if down {
                modifiers.alt_at_focus_loss = false;
            }
            continue;
        }
        if !down {
            continue;
        }
        let mods = modifiers.mods;
        let plain = !(mods.ctrl || mods.alt || mods.super_key || mods.shift);
        pressed.write(KeyPressed {
            typed: typed_char(event, mods),
            chord: if event.repeat { None } else { chord(event, mods) },
            arrow: named_key(&event.logical_key).filter(|s| plain && matches!(s, Special::Left | Special::Right | Special::Up | Special::Down)),
        });
    }
    // The releases are lost with the focus.
    if focus_lost.read().count() > 0 {
        modifiers.alt_at_focus_loss = modifiers.alt_tab();
        modifiers.mods = Mods::NONE;
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_typing(
    mut keys: MessageReader<KeyPressed>,
    time: Res<Time<Real>>,
    mut exercise: ResMut<Exercise>,
    mut progress: ResMut<Progress>,
    grid: Res<Grid>,
    layout: Res<ActiveLayout>,
    mut coach: ResMut<Coach>,
    mut touched: MessageWriter<Touched>,
    mut new_exercise: MessageWriter<NewExercise>,
) {
    if !progress.mode.is_typing() || !exercise.mode.is_typing() {
        keys.clear();
        return;
    }
    let now = time.elapsed_secs_f64();
    for key in keys.read() {
        // Paused, Enter goes on and the other keys wait.
        if exercise.paused {
            if key.chord == Some(Chord::special(Special::Enter)) {
                exercise.tutor.resume(now);
                exercise.paused = false;
                coach.last_touch = now;
            }
            continue;
        }
        // Read without the frosted glass (the translation shown): the clock goes on from this key.
        exercise.tutor.resume(now);
        if exercise.tutor.query == Query::End {
            // Any key starts the next exercise, Backspace goes back one basic lesson as in
            // Klavaro, Tab goes to the suggested drill.
            let Some(chord) = key.chord.filter(|chord| continues(*chord, coach.last_touch, now)) else {
                continue;
            };
            if key.typed == Some(BACKSPACE) && exercise.mode == ExerciseMode::Basic {
                // As Klavaro, from the lesson already increased when the goal was reached.
                let current = progress.current();
                current.basic_lesson = current.basic_lesson.saturating_sub(1).max(1);
                progress.save();
                new_exercise.write_default();
            } else if chord == Chord::special(Special::Tab) && exercise.suggestion.is_some() {
                go_to_suggestion(&exercise, &mut progress, &mut new_exercise);
            } else {
                new_exercise.write_default();
            }
            continue;
        }
        // The books: the arrows move along the text, past what is not worth typing (code).
        if exercise.mode == ExerciseMode::Book
            && let Some(arrow) = key.arrow
        {
            let tutor = &exercise.tutor;
            let target = match arrow {
                Special::Right => tutor.next_word(),
                Special::Left => tutor.previous_word(),
                Special::Down => tutor.next_line(),
                _ => tutor.previous_line(),
            };
            if exercise.tutor.move_to(target, now) == Outcome::Finished {
                coach.last_touch = now;
                if exercise.tutor.n_touchs == 0 {
                    // Nothing typed: on to the next part, nothing to log.
                    next_book_part(&mut progress, &layout.0);
                    progress.save();
                    new_exercise.write_default();
                } else {
                    finish(&mut *exercise, &mut progress, &layout.0);
                    progress.save();
                }
            }
            continue;
        }
        let Some(c) = key.typed else {
            continue;
        };
        let exercise = &mut *exercise;
        let current = progress.current();
        let expected = exercise.tutor.expected();
        let mut hardcore_failed = false;
        let outcome = exercise.tutor.process_touch(c, now, &mut current.klavaro, &grid.0);
        let result = match outcome {
            Outcome::Correct { expected, touch_time } => {
                // The auto shift advice goes as soon as the key is typed right.
                if coach.flash_shift {
                    coach.flash = None;
                    coach.flash_shift = false;
                }
                if let Some(touch_time) = touch_time {
                    let stats = current.key(expected);
                    stats.hits += 1;
                    stats.last = crate::progress::now_unix_seconds();
                    // Klavaro ignores the touch times of 3 seconds or more, the pauses.
                    stats.total_time += touch_time.min(3.0);
                }
                TouchResult::Ok
            }
            Outcome::Wrong { expected, first, .. } => {
                if first {
                    let stats = current.key(expected);
                    stats.misses += 1;
                    stats.last = crate::progress::now_unix_seconds();
                    *exercise.misses.entry(expected).or_default() += 1;
                    // The auto shift: a capital by a key held too long, or not long enough.
                    if layout.0.auto_shift && c != expected {
                        let advice = if c == layout.0.shifted(expected) {
                            current.auto_shift_long += 1;
                            Some("Too long".to_string())
                        } else if expected == layout.0.shifted(c) {
                            current.auto_shift_short += 1;
                            Some("Too short".to_string())
                        } else {
                            None
                        };
                        if let Some(advice) = advice {
                            coach.flash = Some((advice, now + 2.5));
                            coach.flash_shift = true;
                        }
                    }
                }
                if first && crate::difficulty::current().one_error_fails() {
                    hardcore_failed = true;
                }
                TouchResult::Wrong
            }
            Outcome::Finished => TouchResult::Ok,
            Outcome::Erased => TouchResult::Ok,
            Outcome::Beep => TouchResult::Other,
        };
        if outcome == Outcome::Erased {
            // The key typed wrong stays revealed until it is typed right.
            coach.last_touch = now;
        } else if result != TouchResult::Other {
            coach.touched(result == TouchResult::Ok, now);
        }
        let key_of = |c: char| coach.key_of(&layout.0, c);
        touched.write(Touched {
            pressed: key_of(c),
            expected: expected.and_then(key_of),
            result,
            shake: result == TouchResult::Wrong,
            stray: matches!(outcome, Outcome::Wrong { first: false, .. }),
        });
        // Hardcore: the first wrong key fails the exercise, it starts over, not logged.
        if hardcore_failed {
            coach.flash = Some(("Hardcore: one wrong key, the exercise starts over".into(), now + 2.5));
            coach.flash_shift = false;
            new_exercise.write_default();
            break;
        }
        if outcome == Outcome::Finished {
            finish(exercise, &mut progress, &layout.0);
            progress.save();
        } else if exercise.mode == ExerciseMode::Book
            && result == TouchResult::Ok
            && exercise.tutor.cursor > 0
            && exercise.tutor.text[exercise.tutor.cursor - 1] == '\n'
        {
            // A new line of code: its indentation passed, as an editor would.
            let start = exercise.tutor.next_word_from_line_start();
            if start > exercise.tutor.cursor {
                exercise.tutor.move_to(start, now);
            }
        }
    }
}

/// The book goes on at the part after the one of the exercise, past the last one at its end;
/// its share typed kept for the lessons.
fn next_book_part(progress: &mut Progress, layout: &Layout) {
    let typeable = |c: char| layout.locate(c).is_some();
    if let Ok((book, part)) = crate::books::current_part(&progress.books, &typeable) {
        let end = crate::books::BookPlace { chapter: book.chapters.len(), piece: 0 };
        progress.books.set_place(part.next.unwrap_or(end));
        progress.books.remember_percent(&typeable);
    }
}

/// A record is a tenth of a WPM or more over the best: the smallest gain the line can show.
const RECORD_MARGIN: f64 = 0.1;

/// The congratulation for a new best speed of the lesson, with the new speed, the gain and when
/// the previous best was, so that the numbers add up to the speed shown on the counter.
fn record_line(velocity: f64, best: f64, when: &str) -> Option<String> {
    (velocity > 0.0 && velocity - best >= RECORD_MARGIN)
        .then(|| format!("New record! {velocity:.1} WPM, {:.1} faster than your best of {best:.1} WPM, {when}.", velocity - best))
}

/// The most missed characters of an exercise: they blink red on the keyboard, no need to name them.
fn most_missed(exercise: &Exercise) -> Vec<char> {
    let mut missed: Vec<(char, u32)> = exercise.misses.iter().map(|(c, n)| (*c, *n)).collect();
    missed.sort_by_key(|m| std::cmp::Reverse(m.1));
    missed.into_iter().take(N_REVIEW).map(|(c, _)| c).collect()
}

/// Tab at the end of an exercise starts the suggested finger drill.
pub fn go_to_suggestion(exercise: &Exercise, progress: &mut Progress, new_exercise: &mut MessageWriter<NewExercise>) {
    if let Some(Suggestion { finger, .. }) = exercise.suggestion {
        progress.current().finger = finger;
        progress.mode = ExerciseMode::Fingers;
        progress.save();
        new_exercise.write_default();
    }
}

/// The drill of the finger of the most missed key of the exercise, or of the weakest finger.
fn suggest(exercise: &Exercise, progress: &mut Progress, layout: &Layout) -> Option<Suggestion> {
    if !matches!(
        exercise.mode,
        ExerciseMode::Basic
            | ExerciseMode::Adaptability
            | ExerciseMode::Velocity
            | ExerciseMode::Fluidness
            | ExerciseMode::Quotes
            | ExerciseMode::Affirmations
    ) {
        return None;
    }
    let worst = exercise.misses.iter().max_by_key(|(_, n)| **n);
    if let Some((c, n)) = worst
        && *n >= SUGGEST_MISSES
        && let Some(finger) = layout.finger_of(*c).filter(|f| *f != 0)
    {
        return Some(Suggestion { finger, reason: Reason::Missed { key: *c, times: *n } });
    }
    let fingers = progress.current().finger_accuracy(|c| layout.finger_of(c));
    let (finger, accuracy) = fingers.into_iter().filter(|(f, _)| *f != 0).min_by(|a, b| a.1.total_cmp(&b.1))?;
    (accuracy < SUGGEST_ACCURACY).then_some(Suggestion { finger, reason: Reason::Weakest { accuracy } })
}

/// The end of an exercise: the notes, the lesson to go on with, the session logged. The
/// caller saves the progress.
fn finish(exercise: &mut Exercise, progress: &mut Progress, layout: &Layout) {
    let Some(results) = exercise.tutor.results else {
        return;
    };
    let mode = exercise.mode;
    exercise.message = if mode == ExerciseMode::Fluidness && results.n_touchs < klavaro::tutor::MIN_CHARS_TO_LOG {
        format!(
            "This session is not logged: the number of typed characters ({}) must be greater than {}.",
            results.n_touchs,
            klavaro::tutor::MIN_CHARS_TO_LOG
        )
    } else {
        String::new()
    };
    if mode == ExerciseMode::Custom {
        // The next part comes with the next exercise, the last one goes back to the first.
        progress.pasted_part += 1;
    }
    if mode == ExerciseMode::Book {
        // On with the reading, passed or not.
        next_book_part(progress, layout);
    }
    exercise.suggestion = suggest(exercise, progress, layout);
    if exercise.words {
        // Done with the words, passed or not: on with the lesson the drill opened. Not logged
        // as the lesson, its grade is the one of the drill; the minutes still count.
        progress.words_of = None;
        if results.accuracy < goal(mode) {
            exercise.review = most_missed(exercise);
        }
        progress.current().sessions.push(Session {
            mode,
            lesson: None,
            accuracy: results.accuracy,
            velocity: results.velocity,
            fluidness: results.fluidness,
            finished_at: now_unix_seconds(),
            elapsed: results.elapsed,
            quality: None,
            difficulty: crate::difficulty::current(),
        });
        return;
    }
    if results.accuracy < goal(mode) {
        exercise.review = most_missed(exercise);
    }
    let n_layer_lessons = crate::course::layer_lessons(layout).len().max(1);
    let lesson_key = match mode {
        ExerciseMode::Basic | ExerciseMode::Layers => Some(exercise.lesson),
        ExerciseMode::Fingers => Some(exercise.finger as usize),
        _ => None,
    };
    // Against the earlier times of the same lesson: the trend, and a record.
    {
        let same: Vec<&Session> =
            progress.current().sessions.iter().filter(|s| s.mode == mode && s.lesson == lesson_key).collect();
        if let Some(last) = same.last() {
            exercise.trend =
                Some([results.velocity - last.velocity, results.accuracy - last.accuracy, results.fluidness - last.fluidness]);
        }
        if let Some(best) = same.iter().max_by(|a, b| a.velocity.total_cmp(&b.velocity)) {
            exercise.record = record_line(
                results.velocity,
                best.velocity,
                &crate::stats::relative_date(best.finished_at, now_unix_seconds()),
            );
        }
    }
    if mode == ExerciseMode::Basic && results.accuracy >= goal(mode) {
        // The words of the lesson come next, when it has some.
        progress.words_of = Some(exercise.lesson);
    }
    let current = progress.current();
    if mode == ExerciseMode::Basic && results.accuracy >= goal(mode) {
        current.basic_lesson = (exercise.lesson + 1).min(N_BASIC_LESSONS);
        current.basic_unlocked = current.basic_unlocked.max(current.basic_lesson);
    }
    if mode == ExerciseMode::Layers && results.accuracy >= goal(mode) {
        current.layer_lesson = (exercise.lesson + 1).min(n_layer_lessons);
        current.layer_unlocked = current.layer_unlocked.max(current.layer_lesson);
    }
    // A finger drill passed: Enter goes on with the next finger, as with the lessons.
    if mode == ExerciseMode::Fingers
        && results.accuracy >= goal(mode)
        && let Some(next) = crate::drills::next_finger(exercise.finger)
    {
        current.finger = next;
    }
    // An exercise of the sections Fluency and Dexterity passed: Enter goes on with the next one.
    if results.accuracy >= goal(mode)
        && let Some(i) = crate::lessons::EXERCISES.iter().position(|m| *m == mode)
        && let Some(next) = crate::lessons::EXERCISES.get(i + 1)
        // Not into the shortcuts: their screen would replace the results at once.
        && next.is_typing()
    {
        progress.mode = *next;
    }
    let current = progress.current();
    let may_log = mode != ExerciseMode::Fluidness || results.n_touchs >= klavaro::tutor::MIN_CHARS_TO_LOG;
    if may_log {
        current.sessions.push(Session {
            mode,
            lesson: lesson_key,
            accuracy: results.accuracy,
            velocity: results.velocity,
            fluidness: results.fluidness,
            finished_at: now_unix_seconds(),
            elapsed: results.elapsed,
            quality: None,
            difficulty: crate::difficulty::current(),
        });
    }
}

/// No key for [`PAUSE_AFTER`] in the middle of a typing exercise: it pauses from the last key,
/// the wait counts neither in the time nor in the words per minute.
///
/// With the translation shown the text and its English stay in view as long as the reader wants:
/// only the clock stops, no frosted glass, and the next key goes on typing (see `handle_typing`).
fn pause_when_idle(mut exercise: ResMut<Exercise>, coach: Res<Coach>, progress: Res<Progress>, panel: Res<crate::ui::Panel>, time: Res<Time<Real>>) {
    let typing = progress.mode.is_typing() && exercise.tutor.query == Query::ProcessTouches;
    let idle = time.elapsed_secs_f64() - coach.last_touch;
    let reading = (crate::translate::wanted(&progress).is_some() || matches!(progress.mode, ExerciseMode::Words | ExerciseMode::Sentences)) && *panel == crate::ui::Panel::None;
    if typing && !exercise.paused && reading && idle >= PAUSE_AFTER {
        // Through `bypass`: a change of the exercise would build its text again every frame.
        exercise.bypass_change_detection().tutor.pause(coach.last_touch);
    } else if typing && !exercise.paused && (idle >= PAUSE_AFTER || *panel != crate::ui::Panel::None) {
        exercise.tutor.pause(coach.last_touch);
        exercise.paused = true;
    }
}

/// The next key, and the reveal of the next key when the typing stops.
fn update_coach(
    mut coach: ResMut<Coach>,
    exercise: Res<Exercise>,
    drill: Res<crate::shortcuts::Drill>,
    progress: Res<Progress>,
    layout: Res<ActiveLayout>,
    time: Res<Time<Real>>,
) {
    if exercise.is_changed() || layout.is_changed() {
        let layer = (exercise.mode == ExerciseMode::Layers)
            .then(|| crate::course::layer_lessons(&layout.0).get(exercise.lesson.saturating_sub(1)).and_then(|l| l.layer))
            .flatten();
        if coach.layer != layer {
            coach.layer = layer;
        }
    }
    let target = if progress.mode.is_typing() {
        exercise.tutor.expected().map(Target::Char)
    } else {
        drill.expected().map(Target::Chord)
    };
    let typing = exercise.tutor.query == Query::ProcessTouches;
    let stuck = typing
        && stuck_seconds(exercise.mode, &exercise.tutor).is_some_and(|s| time.elapsed_secs_f64() - coach.last_touch > s);
    let always_show = !progress.mode.is_typing();
    // Only the changes, the views follow the changes of the coach.
    if coach.target != target {
        coach.target = target;
    }
    if stuck && !coach.reveal {
        coach.reveal = true;
    }
    if coach.always_show != always_show {
        coach.always_show = always_show;
    }
    if coach.layer_trainer != progress.layer_trainer {
        coach.layer_trainer = progress.layer_trainer;
    }
}

/// The pause before the next key is revealed, `None` when the key is left to the memory.
/// In the courses the first row waits [`STUCK_SECONDS`], each next row twice as long, and the
/// rows after [`PATIENT_ROWS`] reveal only a key not met yet in the exercise. A wrong key and
/// the backspace to erase it are always revealed.
fn stuck_seconds(mode: ExerciseMode, tutor: &Tutor) -> Option<f64> {
    if !matches!(mode, ExerciseMode::Basic | ExerciseMode::Layers) || tutor.expected() == Some(BACKSPACE) {
        return Some(STUCK_SECONDS);
    }
    let before = &tutor.text[..tutor.cursor.min(tutor.text.len())];
    let row = before.iter().filter(|c| **c == '\n').count();
    let met = tutor.current_char().is_some_and(|c| before.contains(&c));
    if row < PATIENT_ROWS {
        Some(STUCK_SECONDS * (1 << row) as f64)
    } else if !met {
        Some(STUCK_SECONDS)
    } else {
        None
    }
}

/// Saves the touches of an exercise not finished yet, a closed browser tab keeps them.
fn autosave(mut progress: ResMut<Progress>, time: Res<Time<Real>>, mut dirty: Local<bool>, mut last: Local<f64>) {
    let now = time.elapsed_secs_f64();
    if progress.is_changed() {
        *dirty = true;
    }
    if *dirty && now - *last >= AUTOSAVE_SECONDS {
        // The save sorts the rankings, it is not a change to save again.
        progress.bypass_change_detection().save();
        *dirty = false;
        *last = now;
    }
}

fn save_on_exit(mut progress: ResMut<Progress>) {
    progress.save();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(text: &str, cursor: usize) -> Tutor {
        let mut tutor = Tutor::new(text);
        tutor.cursor = cursor;
        tutor
    }

    #[test]
    fn a_record_shows_the_new_speed_and_a_visible_gain() {
        assert_eq!(
            record_line(19.0, 18.8, "14 mins ago"),
            Some("New record! 19.0 WPM, 0.2 faster than your best of 18.8 WPM, 14 mins ago.".to_string())
        );
        // Beating the best by a hundredth would read "0.0 faster": not a record.
        assert_eq!(record_line(18.84, 18.8, "14 mins ago"), None);
        assert_eq!(record_line(18.8, 18.8, "14 mins ago"), None);
        assert_eq!(record_line(0.0, 0.0, "now"), None);
    }

    #[test]
    fn the_reveal_waits_longer_on_each_row_then_only_for_new_keys() {
        let text = "fj\nfj\nfj\nfjk\n";
        assert_eq!(stuck_seconds(ExerciseMode::Basic, &at(text, 0)), Some(STUCK_SECONDS));
        assert_eq!(stuck_seconds(ExerciseMode::Basic, &at(text, 3)), Some(2.0 * STUCK_SECONDS));
        assert_eq!(stuck_seconds(ExerciseMode::Layers, &at(text, 6)), Some(4.0 * STUCK_SECONDS));
        // The fourth row: f was met, k was not.
        assert_eq!(stuck_seconds(ExerciseMode::Basic, &at(text, 9)), None);
        assert_eq!(stuck_seconds(ExerciseMode::Basic, &at(text, 11)), Some(STUCK_SECONDS));
        // The other exercises keep the short pause.
        assert_eq!(stuck_seconds(ExerciseMode::Velocity, &at(text, 9)), Some(STUCK_SECONDS));
    }

    /// Types the text of an exercise as the keys would, Enter at the ends of the lines, with
    /// `wrong` keys missed once on the first try.
    fn type_exercise(exercise: &mut Exercise, progress: &mut Progress, grid: &KbdGrid, wrong: usize) -> Outcome {
        let mut now = 0.0;
        let mut last = Outcome::Beep;
        let mut missed = 0;
        while exercise.tutor.query != Query::End {
            let Some(c) = exercise.tutor.expected() else { break };
            now += 0.2;
            if missed < wrong && c != BACKSPACE && c != UPSYM && c != ' ' {
                missed += 1;
                exercise.tutor.process_touch('%', now, &mut progress.current().klavaro, grid);
                now += 0.2;
            }
            last = exercise.tutor.process_touch(c, now, &mut progress.current().klavaro, grid);
        }
        last
    }

    #[test]
    fn any_key_goes_on_from_the_end_but_not_too_soon_nor_a_shortcut() {
        let (last, now) = (10.0, 11.0);
        assert!(continues(Chord::char('a'), last, now));
        assert!(continues(Chord::char('A'), last, now));
        assert!(continues(Chord::special(Special::Enter), last, now));
        assert!(continues(Chord::special(Special::Escape), last, now));
        // A key typed past the end, in full flow.
        assert!(!continues(Chord::char('a'), last, last + 0.2));
        let alt = Mods { alt: true, ..Mods::NONE };
        assert!(!continues(Chord::new(alt, KeyName::Special(Special::Tab)), last, now));
        assert!(!continues(Chord::special(Special::Left), last, now));
        assert!(!continues(Chord::special(Special::Right), last, now));
        assert!(!continues(Chord::special(Special::PageDown), last, now));
    }

    #[test]
    fn a_passed_lesson_goes_on_to_the_next_one_a_failed_one_repeats() {
        let mut progress = Progress { mode: ExerciseMode::Basic, ..Progress::default() };
        let layout = progress.layout.build();
        let grid = layout.klavaro_grid();
        for lesson in 1..=3 {
            let mut exercise = generate(&grid, &layout, &mut progress);
            assert_eq!(exercise.lesson, lesson);
            assert_eq!(type_exercise(&mut exercise, &mut progress, &grid, 0), Outcome::Finished);
            let results = exercise.tutor.results.expect("the results at the end");
            assert_eq!(results.accuracy, 100.0);
            finish(&mut exercise, &mut progress, &layout);
            assert_eq!(progress.current().basic_lesson, lesson + 1, "lesson {lesson} passed");
            assert_eq!(progress.current().basic_unlocked, lesson + 1);
        }
        // A lesson below the goal is typed again.
        let mut exercise = generate(&grid, &layout, &mut progress);
        assert_eq!(exercise.lesson, 4);
        let n = exercise.tutor.text.len();
        assert_eq!(type_exercise(&mut exercise, &mut progress, &grid, n / 5), Outcome::Finished);
        assert!(exercise.tutor.results.unwrap().accuracy < klavaro::basic::GOAL_ACCURACY);
        finish(&mut exercise, &mut progress, &layout);
        assert_eq!(progress.current().basic_lesson, 4);
        assert_eq!(progress.current().basic_unlocked, 4);
        assert_eq!(generate(&grid, &layout, &mut progress).lesson, 4);
    }

    #[test]
    fn the_words_follow_a_passed_drill_and_do_not_hold_the_course_back() {
        let mut progress = Progress { mode: ExerciseMode::Basic, layout: crate::layout::LayoutId::QwertyUs, ..Progress::default() };
        let layout = progress.layout.build();
        let grid = layout.klavaro_grid();
        // The first lesson whose keys make enough real words.
        let lesson = (1..=N_BASIC_LESSONS).find(|l| basic_words(&grid, *l, crate::language::Language::English).is_some()).expect("a lesson with words");
        progress.current().basic_lesson = lesson;
        progress.current().basic_unlocked = lesson;
        // The drill alone, no words in it.
        let mut drill = generate(&grid, &layout, &mut progress);
        assert!(!drill.words);
        let words = basic_words(&grid, lesson, crate::language::Language::English).unwrap();
        assert!(!drill.tutor.text.iter().collect::<String>().contains(words.trim()));
        type_exercise(&mut drill, &mut progress, &grid, 0);
        finish(&mut drill, &mut progress, &layout);
        assert_eq!(progress.current().basic_lesson, lesson + 1);
        // Then its words, of the same lesson.
        let mut exercise = generate(&grid, &layout, &mut progress);
        assert!(exercise.words);
        assert_eq!(exercise.lesson, lesson);
        // Failed, they are not typed again: the next drill.
        let n = exercise.tutor.text.len();
        type_exercise(&mut exercise, &mut progress, &grid, n / 4);
        assert!(exercise.tutor.results.unwrap().accuracy < goal(ExerciseMode::Basic));
        let sessions = progress.current().sessions.len();
        finish(&mut exercise, &mut progress, &layout);
        assert_eq!(progress.words_of, None);
        assert_eq!(progress.current().basic_lesson, lesson + 1);
        // Logged without a lesson: the grade of the lesson is the drill's.
        assert_eq!(progress.current().sessions.len(), sessions + 1);
        assert_eq!(progress.current().sessions.last().unwrap().lesson, None);
        let next = generate(&grid, &layout, &mut progress);
        assert!(!next.words);
        assert_eq!(next.lesson, lesson + 1);
        // A failed drill has no words after it.
        let mut failed = generate(&grid, &layout, &mut progress);
        let n = failed.tutor.text.len();
        type_exercise(&mut failed, &mut progress, &grid, n / 4);
        finish(&mut failed, &mut progress, &layout);
        assert_eq!(progress.words_of, None);
    }

    #[test]
    fn a_passed_finger_drill_goes_on_to_the_next_finger() {
        let mut progress = Progress { mode: ExerciseMode::Fingers, ..Progress::default() };
        progress.current().finger = 8;
        let layout = progress.layout.build();
        let grid = layout.klavaro_grid();
        // Failed: the same finger again.
        let mut exercise = generate(&grid, &layout, &mut progress);
        assert_eq!(exercise.finger, 8);
        let n = exercise.tutor.text.len();
        assert_eq!(type_exercise(&mut exercise, &mut progress, &grid, n / 5), Outcome::Finished);
        finish(&mut exercise, &mut progress, &layout);
        assert_eq!(progress.current().finger, 8);
        // Passed: the next finger, the last one stays.
        let mut exercise = generate(&grid, &layout, &mut progress);
        assert_eq!(type_exercise(&mut exercise, &mut progress, &grid, 0), Outcome::Finished);
        finish(&mut exercise, &mut progress, &layout);
        assert_eq!(progress.current().finger, 9);
        let mut exercise = generate(&grid, &layout, &mut progress);
        assert_eq!(exercise.finger, 9);
        assert_eq!(type_exercise(&mut exercise, &mut progress, &grid, 0), Outcome::Finished);
        finish(&mut exercise, &mut progress, &layout);
        assert_eq!(progress.current().finger, 9);
    }
}
