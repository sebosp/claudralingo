//! A finger drill: the notes as a tablature the whole width, the main view, and under it the
//! same notes on a score, column for column, played on the instrument (heard by the microphone)
//! or tapped on the tablature. The accuracy and the speed are recorded; a pause longer than the
//! hint delay names the next note and the finger, at the right where nothing moves. While a
//! note sounds, the guide says which finger and how far sharp or flat it is.
//!
//! As in the typing exercises: a bar at the top shows how far the round is, Space or Enter
//! pauses it (and
//! [`PAUSE_AFTER`] seconds without a note do), F5 starts it again, the results come at the end
//! in columns with the grade.
//!
//! With the metronome the notes are also checked in time, and the tempo of the drill goes up to
//! its target round after round, see [`crate::guitar::tempo`].
use bevy::color::Mix;
use bevy::ecs::system::SystemParam;
use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::guitar::audio::NoteHeard;
use crate::guitar::drills::{SHAPES, Step, gap_shape};
use crate::guitar::exercises::{Catalog, Exercise, Kind, group_example, skip_name, stars};
use crate::guitar::fretboard::FretTapped;
use crate::guitar::metronome::{BEATS_PER_BAR, Metronome, PlayNote};
use crate::guitar::music::{Instrument, Spelled, midi_name};
use crate::guitar::progress::Progress;
use crate::guitar::screens::Expected;
use crate::guitar::screens::drills::SelectedLevel;
use crate::guitar::settings::Settings;
use crate::guitar::staff::{NoteValue, ScoreNote, ScoreView, draw_score, spawn_score};
use crate::guitar::storage::now_unix_seconds;
use crate::guitar::tempo::{BPM_STEP, TIMING_GOAL, TempoChange, after_round, notes_in_rhythm, notes_in_time, set_tempo, tempo_of};
use crate::guitar::ui::{
    Btn, Fonts, Icons, Screen, colors, label, percent_text, screen_root, scroll_area, size, small_button,

};

/// The accuracy of a clean round with the metronome: two stars, at the difficulty in play.
pub fn goal() -> f32 {
    crate::guitar::exercises::star_accuracy(crate::guitar::exercises::STAR_ACCURACY[1], crate::difficulty::current())
}
/// The bars in the tablature and the score: one behind the current one, two ahead.
const BARS_SHOWN: usize = 4;
/// The height of a string row of the tablature, in pixels.
const TAB_ROW: f32 = 32.0;
/// The string names of the tablature and the clef of the score, left of the columns.
const GUTTER: f32 = 44.0;
/// Without a note for this long in the middle of a round it pauses, as the typing exercises do
/// after their own delay; the hint comes before, after the hint delay of the settings.
pub const PAUSE_AFTER: f32 = 7.5;
/// The seconds a change of tempo stays announced after the round starts.
const NOTICE_SECONDS: f32 = 8.0;

pub struct DrillPlugin;

impl Plugin for DrillPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Drill), spawn)
            .add_systems(
                OnExit(Screen::Drill),
                |mut expected: ResMut<Expected>, mut metronome: ResMut<Metronome>, mut fretting: ResMut<crate::hands::FrettingTarget>| {
                    *expected = Expected::default();
                    metronome.on = false;
                    fretting.0 = None;
                },
            )
            .add_systems(
                Update,
                (
                    (keys, run_clock, play, idle, render).chain(),
                    metronome_panel,
                    show_pause,
                    show_progress,
                    hide_top_bar,
                    hand_target,
                    show_countdown,
                    show_play_notes,
                )
                    .run_if(in_state(Screen::Drill)),
            );
    }
}

#[derive(Resource)]
struct Drill {
    exercise: Exercise,
    catalog: Catalog,
    instrument: Instrument,
    steps: Vec<Step>,
    index: usize,
    correct: u32,
    wrong: u32,
    /// The time of the first note, the speed is measured from it.
    started: Option<f32>,
    ended: Option<f32>,
    waiting_since: f32,
    hinted: bool,
    feedback: String,
    /// The real times of the right notes, with the metronome.
    hits: Vec<f32>,
    /// The tempo of this round and the target of the drill; for a song, in percent of the tempo
    /// of the score.
    bpm: u32,
    target: u32,
    /// A section of a song.
    song: Option<SongPart>,
    /// The tempo changed by the last round, told for a moment when the next round starts.
    notice: Option<(String, Color)>,
    notice_until: f32,
    dirty: bool,
    /// Paused by Enter or a long wait, since these times (virtual, real).
    paused: Option<(f32, f32)>,
    /// The notes per beat of a drill, for its bars.
    per_beat: u8,
    /// The name of the drill, for the results.
    title: String,
    /// The finger of the note just played and until when it sounds: the hand keeps it up for
    /// the length of the note before the next finger rises.
    held: Option<(u8, f32)>,
    /// At the end: the stars of the round and the next level open, for Enter.
    earned: u8,
    next: Option<String>,
    /// With the metronome the round runs on a clock, see [`Clock`]; without it, it waits for
    /// each note.
    clock: Clock,
    /// The seconds of each note from the first one, at the tempo of the round.
    offsets: Vec<f32>,
    /// The note of the current slot was played.
    slot_hit: bool,
    /// The slots that went by without their note.
    missed: u32,
    /// The next note whose reference sound is due.
    next_reference: usize,
    /// The round stopped: too many notes missed.
    failed: bool,
    /// How each note went, once played or gone by.
    outcomes: Vec<Option<Outcome>>,
    /// A wrong note was heard for the note of now.
    slipped: bool,
    /// On the clock: how late each right note was against its time, the player's own delay is
    /// their median (the sound card, the microphone).
    late_by: Vec<f32>,
}

/// How a note of the round went, its color in the tablature and on the score as the characters
/// typed in the touch typing: right, right after a slip or off the beat, missed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Outcome {
    Right,
    Retouched,
    Missed,
}

impl Outcome {
    fn color(self) -> Color {
        match self {
            Outcome::Right => colors::correct(),
            Outcome::Retouched => colors::retouched(),
            Outcome::Missed => colors::bad(),
        }
    }
}

/// The clock of a round with the metronome: Space starts two bars of clicks (READY!, SET!), then
/// the notes come at their time (GO!), each in its slot, missed when its slot goes by.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Clock {
    /// No metronome: the round waits for each note.
    Free,
    /// Waiting for Space.
    Waiting,
    /// The two bars before the first note, from this real time.
    CountIn { start: f32 },
    /// The first note at this real time.
    Running { start: f32 },
}

/// The beats before the first note: two bars.
const COUNT_IN_BEATS: f32 = 2.0 * BEATS_PER_BAR as f32;
/// The microphone hears a note this long after the pluck: the slots are that much later.
const HEARING_DELAY: f32 = 0.08;

/// What a section of a song adds to its steps.
struct SongPart {
    /// Every note of the chord of each step, any is right.
    chords: Vec<Vec<i32>>,
    /// The time of each step in the score, in quarter notes.
    times: Vec<f32>,
    /// The tempo of the score.
    tempo: f32,
}

impl Drill {
    fn current(&self) -> Option<Step> {
        self.steps.get(self.index).copied()
    }

    /// In the middle of a round: a note played, not the last.
    fn playing(&self) -> bool {
        self.started.is_some() && self.ended.is_none()
    }

    /// The bar of step `i`, from 0: four beats, the rhythm of the score for a song.
    fn bar_of(&self, i: usize) -> usize {
        match &self.song {
            Some(song) => song.times.get(i).map_or(0, |t| (t / BEATS_PER_BAR as f32).floor().max(0.0) as usize),
            None => i / (BEATS_PER_BAR as usize * self.per_beat.max(1) as usize),
        }
    }

    /// The columns shown: the bar before the current one, the current bar and the two after it
    /// (the first four bars at the start), each column a note in the tablature and the score.
    fn window(&self) -> std::ops::Range<usize> {
        let current = self.bar_of(self.index.min(self.steps.len().saturating_sub(1)));
        let first = current.saturating_sub(1);
        let bars = first..first + BARS_SHOWN;
        let start = (0..self.steps.len()).find(|i| bars.contains(&self.bar_of(*i))).unwrap_or(0);
        let end = (start..self.steps.len()).find(|i| self.bar_of(*i) >= bars.end).unwrap_or(self.steps.len());
        start..end.max(start + 1)
    }

    /// The length of the note of step `i` on the score: the rhythm of the score for a song,
    /// the notes per beat of the metronome for a drill.
    fn value(&self, i: usize, notes_per_beat: u8) -> NoteValue {
        match &self.song {
            Some(song) => match (song.times.get(i), song.times.get(i + 1)) {
                (Some(a), Some(b)) => NoteValue::of_quarters(b - a),
                _ => NoteValue::Quarter,
            },
            None => NoteValue::per_beat(notes_per_beat),
        }
    }

    /// The seconds the note of step `i` lasts at the tempo of the round: its length on the score
    /// (a quarter note is a beat) at the tempo of the clicks.
    fn note_seconds(&self, i: usize) -> f32 {
        let quarters = match self.value(i, self.per_beat) {
            NoteValue::Whole => 4.0,
            NoteValue::Half => 2.0,
            NoteValue::Quarter => 1.0,
            NoteValue::Eighth => 0.5,
            NoteValue::Sixteenth => 0.25,
        };
        let quarters = match (&self.song, self.per_beat) {
            (None, 3) => 1.0 / 3.0,
            _ => quarters,
        };
        quarters * 60.0 / self.metronome_bpm().max(1) as f32
    }

    /// The seconds of each note from the first, at the tempo of the clicks: the rhythm of the
    /// score for a song, the notes per beat for a drill.
    fn compute_offsets(&self) -> Vec<f32> {
        let quarter = 60.0 / self.metronome_bpm().max(1) as f32;
        match &self.song {
            Some(song) => {
                let first = song.times.first().copied().unwrap_or(0.0);
                song.times.iter().map(|t| (t - first) * quarter).collect()
            }
            None => {
                let mut at = 0.0;
                (0..self.steps.len())
                    .map(|i| {
                        let this = at;
                        at += self.note_seconds(i);
                        this
                    })
                    .collect()
            }
        }
    }

    /// When the slot of note `i` closes, from the first note: halfway to the next note, the
    /// hearing delay later.
    fn slot_end(&self, i: usize) -> f32 {
        let at = self.offsets.get(i).copied().unwrap_or(0.0);
        let end = match self.offsets.get(i + 1) {
            Some(next) => (at + next) / 2.0,
            None => at + self.note_seconds(i) / 2.0,
        };
        end + HEARING_DELAY
    }

    /// How note `i` went.
    fn mark(&mut self, i: usize, outcome: Outcome) {
        if self.outcomes.len() < self.steps.len() {
            self.outcomes.resize(self.steps.len(), None);
        }
        if let Some(slot) = self.outcomes.get_mut(i) {
            *slot = Some(outcome);
        }
    }

    fn outcome(&self, i: usize) -> Option<Outcome> {
        self.outcomes.get(i).copied().flatten()
    }

    /// A right note on the clock at real time `t` from the first note: in time against the
    /// player's own delay (the median so far), as [`notes_in_time`] counts it.
    fn timed_outcome(&mut self, t: f32) -> Outcome {
        let at = self.offsets.get(self.index).copied().unwrap_or(0.0);
        self.late_by.push(t - at);
        let mut sorted = self.late_by.clone();
        sorted.sort_by(f32::total_cmp);
        let median = sorted[sorted.len() / 2];
        let gap = self.note_seconds(self.index);
        let tolerance = (0.2 * gap).clamp(0.06, 0.12);
        if self.slipped || (t - at - median).abs() > tolerance { Outcome::Retouched } else { Outcome::Right }
    }

    /// The slots that can go by without their note before the round fails: what the pass (Good)
    /// leaves.
    fn misses_allowed(&self) -> u32 {
        let pass = crate::lessons::guitar_goal(crate::difficulty::current()) as f32;
        ((1.0 - pass) * self.steps.len() as f32).floor() as u32
    }

    /// The round runs on the clock of the metronome.
    fn timed(&self) -> bool {
        self.clock != Clock::Free
    }

    /// A bar line before step `i`, in the tablature and on the score.
    fn bar_before(&self, i: usize) -> bool {
        i > 0 && i < self.steps.len() && self.bar_of(i) > self.bar_of(i - 1)
    }

    /// Pauses the round: the clock, the clicks and the notes wait.
    fn pause(&mut self, now: f32, real: f32, metronome: &mut Metronome) {
        if self.paused.is_none() && self.playing() {
            self.paused = Some((now, real));
            metronome.running = false;
            self.dirty = true;
        }
    }

    /// Goes on after a pause: the time paused is not counted, the beats keep their place.
    fn resume(&mut self, now: f32, real: f32, metronome: &mut Metronome) {
        let Some((at, real_at)) = self.paused.take() else { return };
        let (gone, real_gone) = (now - at, real - real_at);
        if let Clock::CountIn { start } | Clock::Running { start } = &mut self.clock {
            *start += real_gone;
        }
        if let Some(started) = &mut self.started {
            *started += gone;
        }
        for hit in &mut self.hits {
            *hit += real_gone;
        }
        self.waiting_since = now;
        self.hinted = false;
        metronome.resume(real_gone as f64);
        self.dirty = true;
    }

    fn accuracy(&self) -> f32 {
        let total = self.correct + self.wrong;
        if total == 0 { 0.0 } else { self.correct as f32 / total as f32 }
    }

    fn notes_per_minute(&self, now: f32) -> f32 {
        let Some(start) = self.started else {
            return 0.0;
        };
        let elapsed = self.ended.unwrap_or(now) - start;
        if elapsed < 0.5 || self.correct < 2 { 0.0 } else { (self.correct - 1) as f32 / elapsed * 60.0 }
    }

    /// The tempo of the clicks: the tempo of the drill, or its percent of the score's.
    fn metronome_bpm(&self) -> u32 {
        match &self.song {
            Some(song) => ((song.tempo * self.bpm as f32 / 100.0).round() as u32).max(20),
            None => self.bpm,
        }
    }

    /// The share of the notes in time with the metronome, `None` before the first one: on the
    /// slots of the beat, or on the rhythm of the score for a song.
    fn in_time(&self, notes_per_beat: u8) -> Option<f32> {
        if self.hits.is_empty() {
            return None;
        }
        let in_time = match &self.song {
            Some(song) => {
                let n = self.hits.len().min(song.times.len());
                notes_in_rhythm(&self.hits[..n], &song.times[..n], 60.0 / self.metronome_bpm().max(1) as f32)
            }
            None => notes_in_time(&self.hits, 60.0 / self.bpm.max(1) as f32 / notes_per_beat.max(1) as f32),
        };
        Some(in_time as f32 / self.hits.len() as f32)
    }

    /// A note heard is right: the note of the step, an octave apart, or a note of its chord.
    fn accepts(&self, midi: i32) -> bool {
        let Some(step) = self.current() else { return false };
        let expected = self.instrument.midi_at(step.position);
        let octave = |a: i32, b: i32| (a - b).abs() % 12 == 0 && (a - b).abs() <= 12;
        octave(midi, expected) || self.song.as_ref().and_then(|s| s.chords.get(self.index)).is_some_and(|chord| chord.contains(&midi))
    }
}

#[derive(Component)]
struct TabView;

/// A value of the line beside the note, readable from the instrument.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Hud {
    Right,
    InTime,
}

/// The fill of the progress bar at the top.
#[derive(Component)]
struct ProgressFill;

/// The frosted glass over a paused round.
#[derive(Component)]
struct PauseOverlay;

/// The metronome section, opened and closed by the gear.
#[derive(Component)]
struct MetronomeSection;

/// The note to play, big, and where it is.
#[derive(Component)]
struct NoteBig;

/// READY!, SET!, GO! over the round, and "Press Space to start" before it.
#[derive(Component)]
struct Countdown;

#[derive(Component)]
struct Summary;

/// The root of the screen, the summary goes over it.
#[derive(Component)]
struct DrillRoot;

/// The texts of the metronome panel.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum PanelText {
    Bpm,
}

/// The metronome on/off button.
#[derive(Component)]
struct ToggleButton;

/// A beat of the bar, lit when it clicks.
#[derive(Component)]
struct BeatDot(u64);

/// What a new round needs: the drill, the metronome and the times.
#[derive(SystemParam)]
struct Round<'w, 's> {
    drill: ResMut<'w, Drill>,
    metronome: ResMut<'w, Metronome>,
    time: Res<'w, Time>,
    real: Res<'w, Time<Real>>,
    commands: Commands<'w, 's>,
    summaries: Query<'w, 's, Entity, With<Summary>>,
}

impl Round<'_, '_> {
    /// The drill from its first note, the metronome from the first beat of a bar.
    fn restart(&mut self) {
        let drill = &mut *self.drill;
        drill.index = 0;
        drill.correct = 0;
        drill.wrong = 0;
        drill.started = None;
        drill.ended = None;
        drill.waiting_since = self.time.elapsed_secs();
        drill.hinted = false;
        drill.feedback.clear();
        drill.hits.clear();
        drill.paused = None;
        drill.held = None;
        drill.slot_hit = false;
        drill.missed = 0;
        drill.next_reference = 0;
        drill.failed = false;
        drill.outcomes = vec![None; drill.steps.len()];
        drill.slipped = false;
        drill.late_by.clear();
        drill.offsets.clear();
        drill.clock = if self.metronome.on { Clock::Waiting } else { Clock::Free };
        drill.earned = 0;
        drill.next = None;
        drill.notice_until = if drill.notice.is_some() { self.time.elapsed_secs() + NOTICE_SECONDS } else { 0.0 };
        drill.dirty = true;
        self.metronome.bpm = drill.metronome_bpm();
        self.metronome.restart(self.real.elapsed_secs_f64());
        if drill.timed() {
            self.metronome.running = false;
        }
        for summary in &self.summaries {
            self.commands.entity(summary).despawn();
        }
    }

    /// A new tempo or target for this drill, saved; the round starts again.
    fn retempo(&mut self, progress: &mut Progress, settings: &Settings, bpm: u32) {
        let record = progress.of(&settings.instrument().key()).exercises.entry(self.drill.exercise.key.clone()).or_default();
        set_tempo(record, bpm);
        (self.drill.bpm, self.drill.target) = tempo_of(record);
        progress.save();
        self.restart();
    }
}

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    (fonts, icons): (Res<Fonts>, Res<Icons>),
    settings: Res<Settings>,
    selected: Res<SelectedLevel>,
    progress: Res<Progress>,
    library: Res<crate::guitar::library::Library>,
    mut metronome: ResMut<Metronome>,
    (time, real): (Res<Time>, Res<Time<Real>>),
) {
    let fonts = &*fonts;
    let catalog = settings.catalog();
    // A section of a song of the library, or an exercise of the catalog.
    let from_song = song_drill(&selected.0, &library, settings.instrument);
    let (exercise, instrument, steps, song) = match from_song {
        Some((exercise, practice)) => {
            let part = SongPart { chords: practice.chords, times: practice.times, tempo: practice.tempo };
            (exercise, practice.instrument, practice.steps, Some(part))
        }
        None => {
            let exercise = catalog.find(&selected.0).or_else(|| catalog.exercises().next()).cloned().expect("exercises");
            let instrument = settings.instrument();
            let steps = catalog.steps(&exercise, &instrument);
            (exercise, instrument, steps, None)
        }
    };
    let record = progress.get(&settings.instrument().key()).and_then(|p| p.exercises.get(&exercise.key)).cloned().unwrap_or_default();
    let (bpm, target) = tempo_of(&record);
    // "Sequence 03/48" and the order of its fingers, as the typing's "Lesson 7" and its keys.
    let (title, keys) = match exercise.kind {
        Kind::Song => (exercise.name.clone(), String::new()),
        Kind::Finger { .. } => (catalog.lesson_name(&exercise.key), exercise.label.clone()),
        _ => (catalog.lesson_name(&exercise.key), String::new()),
    };
    // The score has room for every note of the drill, its height does not change.
    let clef = instrument.kind.clef();
    let score = ScoreView::new(clef, steps.iter().map(|step| crate::guitar::music::staff_position(clef, written(&instrument, step))));
    commands.insert_resource(Drill {
        exercise: exercise.clone(),
        catalog: catalog.clone(),
        instrument: instrument.clone(),
        steps,
        index: 0,
        correct: 0,
        wrong: 0,
        started: None,
        ended: None,
        waiting_since: time.elapsed_secs(),
        hinted: false,
        feedback: String::new(),
        hits: Vec::new(),
        bpm,
        target,
        song,
        notice: None,
        notice_until: 0.0,
        dirty: true,
        paused: None,
        per_beat: settings.notes_per_beat,
        title: title.clone(),
        held: None,
        earned: 0,
        next: None,
        clock: if settings.metronome { Clock::Waiting } else { Clock::Free },
        offsets: Vec::new(),
        slot_hit: false,
        missed: 0,
        next_reference: 0,
        failed: false,
        outcomes: Vec::new(),
        slipped: false,
        late_by: Vec::new(),
    });
    metronome.on = settings.metronome;
    metronome.bpm = match &from_tempo(&library, &selected.0) {
        Some(tempo) => ((tempo * bpm as f32 / 100.0).round() as u32).max(20),
        None => bpm,
    };
    metronome.restart(real.elapsed_secs_f64());
    // With the metronome the clicks wait for Space.
    if settings.metronome {
        metronome.running = false;
    }
    let mut hand_root = Entity::PLACEHOLDER;
    commands.spawn((screen_root(Screen::Drill), DrillRoot)).with_children(|root| {
        crate::guitar::ui::spawn_drill_bar(root, &title, &keys, fonts);
        // How far the round is, the whole width, as in the typing exercises.
        root.spawn((Node { width: percent(100), height: px(6), flex_shrink: 0.0, ..default() }, BackgroundColor(colors::button()), Pickable::IGNORE))
            .with_children(|track| {
                track.spawn((
                    Node { width: percent(0), height: percent(100), border_radius: BorderRadius::right(px(3)), ..default() },
                    BackgroundColor(colors::accent()),
                    ProgressFill,
                    Pickable::IGNORE,
                ));
            });
        root.spawn(scroll_area()).observe(crate::guitar::ui::scroll_on_wheel).observe(crate::guitar::ui::scroll_on_drag).with_children(|body| {
            // What the drill is, the note to play big enough to read from the instrument, how the
            // round goes; the hints at the right, in a place of their own: nothing moves when
            // they come and go.
            body.spawn(Node {
                width: percent(100),
                flex_direction: FlexDirection::Row,
                flex_wrap: FlexWrap::Wrap,
                align_items: AlignItems::Center,
                column_gap: px(24),
                row_gap: px(8),
                flex_shrink: 0.0,
                ..default()
            })
            .with_children(|row| {
                spawn_description(row, &exercise, &catalog, &instrument, fonts);
                row.spawn(Node { flex_grow: 1.0, ..default() });
                // The values in columns of a fixed width: the digits change, nothing moves.
                row.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(20), row_gap: px(4), ..default() }).with_children(|values| {
                    // The progress bar at the top counts the notes.
                    for (hud, caption, width) in [(Hud::Right, "accurate", 86.0), (Hud::InTime, "in time", 86.0)] {
                        values
                            .spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Baseline, column_gap: px(6), ..default() })
                            .with_children(|item| {
                                item.spawn((
                                    Node { width: px(width), justify_content: JustifyContent::End, flex_shrink: 0.0, ..default() },
                                    // Monospaced: "86%" and "100%" end at the same place, nothing jumps.
                                    children![(label("-", fonts.mono(size::NUMBER * 0.8), colors::text()), hud)],
                                ));
                                item.spawn(label(caption, fonts.text(size::TEXT), colors::dim()));
                            });
                    }
                });
            });
            // In the middle of the screen, read together from the instrument: the note to play,
            // then the note heard between its arrows (how far, which way). No words: the place
            // says which is which (2026-11-28).
            body.spawn((
                Node { width: percent(100), flex_direction: FlexDirection::Row, justify_content: JustifyContent::Center, align_items: AlignItems::Center, column_gap: px(40), flex_shrink: 0.0, ..default() },
                Pickable::IGNORE,
            ))
            .with_children(|middle| {
                // A box of a fixed width, the name from its left: a sharp or a flat only adds to
                // the right of the letter, nothing else moves (2026-11-28).
                middle.spawn((
                    Node { width: px(size::HERO * 2.6), flex_shrink: 0.0, justify_content: JustifyContent::Start, overflow: Overflow::clip(), ..default() },
                    Pickable::IGNORE,
                    children![(label("", fonts.display(size::HERO * 1.6), colors::text()), NoteBig)],
                ));
                crate::guitar::tuner::spawn_arrow_tuner(middle, fonts, size::HERO * 1.6);
            });
            spawn_metronome_panel(body, fonts, &icons, exercise.kind == Kind::Song, settings.metronome_panel);
            // The tablature, the main view, and the same notes on the score under it, in the same
            // columns.
            body.spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(10),
                    padding: UiRect::axes(px(12), px(10)),
                    border_radius: BorderRadius::all(px(8)),
                    flex_shrink: 0.0,
                    ..default()
                },
                BackgroundColor(colors::paper()),
            ))
            .with_children(|sheet| {
                // The score on top, the tablature under it, by the hand: the tablature can fold
                // away one day as the keyboard of the typing does.
                spawn_score(sheet, score);
                sheet.spawn((Node { width: percent(100), flex_direction: FlexDirection::Column, ..default() }, TabView));
            });
        });
        // The fretting hand under the tablature, centered and fixed at the bottom as the hands
        // under the keyboard of the typing: the finger of the next note lifts. Room above it for
        // the lift, nothing around it changes height.
        hand_root = root
            .spawn((
                Node {
                    width: percent(100),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::End,
                    padding: UiRect { top: px(14), bottom: px(10), ..default() },
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        // The count-in of a round on the clock, big over the top of the screen. Above the screen
        // root (GlobalZIndex 60): at 5 it was drawn under it and never seen (2026-11-28).
        root.spawn((
            Node { position_type: PositionType::Absolute, top: px(56), width: percent(100), justify_content: JustifyContent::Center, ..default() },
            Pickable::IGNORE,
            GlobalZIndex(61),
            children![(label("", fonts.display(size::HERO * 1.4), colors::accent()), Countdown)],
        ));
        // Over the round while it is paused, Enter or a click goes on.
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                display: Display::None,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(colors::bg().with_alpha(0.82)),
            PauseOverlay,
        ))
        .with_children(|overlay| {
            overlay.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(10), ..default() }, Pickable::IGNORE)).with_children(|bars| {
                for _ in 0..2 {
                    bars.spawn((Node { width: px(14), height: px(52), border_radius: BorderRadius::all(px(3)), ..default() }, BackgroundColor(colors::text())));
                }
            });
            overlay.spawn((Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(12), ..default() }, Pickable::IGNORE)).with_children(
                |line| {
                    line.spawn(label("Press", fonts.text(22.0), colors::text()));
                    line.spawn((
                        Node { padding: UiRect::axes(px(12), px(4)), border: UiRect::all(px(2)), border_radius: BorderRadius::all(px(6)), ..default() },
                        BorderColor::all(colors::ok()),
                        BackgroundColor(colors::panel()),
                        children![label("Space", fonts.bold(20.0), colors::ok())],
                    ));
                    line.spawn(label("to continue", fonts.text(22.0), colors::text()));
                },
            );
        })
        .observe(|_: On<PointerClick>, mut drill: ResMut<Drill>, mut metronome: ResMut<Metronome>, time: Res<Time>, real: Res<Time<Real>>| {
            drill.resume(time.elapsed_secs(), real.elapsed_secs(), &mut metronome);
        });
    });
    if hand_root != Entity::PLACEHOLDER {
        crate::hands::spawn_fretting_hand(&mut commands, hand_root, settings.left_handed);
    }
}

/// The note of a step as written for the instrument.
fn written(instrument: &Instrument, step: &Step) -> Spelled {
    step.note.unwrap_or_else(|| Spelled::from_midi(instrument.midi_at(step.position), false)).written()
}

/// The exercise and the steps of a section of a song, by its key.
fn song_drill(
    key: &str,
    library: &crate::guitar::library::Library,
    kind: crate::guitar::music::InstrumentKind,
) -> Option<(Exercise, crate::guitar::song::Practice)> {
    let (id, track, measures) = crate::guitar::library::parse_key(key)?;
    let song = library.get(id)?;
    let section = song
        .data
        .sections()
        .into_iter()
        .find(|s| s.measures == measures)
        .unwrap_or(crate::guitar::song::Section { name: format!("Bars {}-{}", measures.start + 1, measures.end), measures: measures.clone() });
    let practice = song.data.practice(track, &section, kind)?;
    let exercise =
        Exercise { key: key.to_string(), kind: Kind::Song, name: format!("{}, {}", song.data.title, section.name), label: section.name };
    Some((exercise, practice))
}

/// The tempo of the score of a section, for a song.
fn from_tempo(library: &crate::guitar::library::Library, key: &str) -> Option<f32> {
    let (id, _, measures) = crate::guitar::library::parse_key(key)?;
    library.get(id)?.data.measures.get(measures.start).map(|m| m.tempo)
}

/// What the exercise is: the shape drawn with the finger colors, or the scale and its notes.
fn spawn_description(
    body: &mut ChildSpawnerCommands,
    exercise: &Exercise,
    catalog: &Catalog,
    instrument: &crate::guitar::music::Instrument,
    fonts: &Fonts,
) {
    body.spawn(Node {
        flex_direction: FlexDirection::Row,
        flex_wrap: FlexWrap::Wrap,
        column_gap: px(14),
        row_gap: px(6),
        align_items: AlignItems::Center,
        ..default()
    })
    .with_children(|row| match exercise.kind {
        // The fingers in their colors; the same order without colors beside them said nothing more.
        Kind::Finger { shape, .. } => crate::guitar::diagram::spawn_shape_diagram(row, &SHAPES[shape], fonts),
        Kind::Gaps { gap } => {
            if let Some(shape) = gap_shape(gap, instrument.frets) {
                crate::guitar::diagram::spawn_shape_diagram(row, &shape, fonts)
            }
        }
        Kind::Scale { .. } | Kind::Permutation { .. } => {
            let scale = &catalog.scale;
            let how = match exercise.kind {
                Kind::Scale { group, skip } => format!("{}, {}", skip_name(skip).to_lowercase(), group_example(group)),
                Kind::Permutation { order, len } => {
                    format!("adjacent strings, the notes in the order {}", crate::guitar::exercises::permutation_example(&order[..len as usize]))
                }
                _ => String::new(),
            };
            row.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(2), ..default() }).with_children(|c| {
                c.spawn(label(format!("{}: {}", scale.name(), scale.note_names().join(" ")), fonts.bold(17.0), colors::text()));
                c.spawn(label(
                    format!("{} notes per string, {how}: up and back down", scale.family.notes_per_string()),
                    fonts.text(15.0),
                    colors::dim(),
                ));
            });
        }
        Kind::Shifts { growth } => {
            let frets: Vec<String> = crate::guitar::drills::shift_positions(growth, instrument.frets).iter().map(|f| f.to_string()).collect();
            row.spawn(label(
                format!("One finger per fret from fret {}, up the neck on a string and down on the next", frets.join(", then ")),
                fonts.text(16.0),
                colors::dim(),
            ));
        }
        Kind::Song => {
            row.spawn(label(
                "The notes of the score, in order. A chord shows its highest note; any of its notes is right.",
                fonts.text(16.0),
                colors::dim(),
            ));
        }
    });
}

/// The metronome section, under the gear: the metronome on or off (its icon, beside the beats
/// of the bar), the tempo and the target. The rhythm is on the score.
fn spawn_metronome_panel(body: &mut ChildSpawnerCommands, fonts: &Fonts, icons: &Icons, song: bool, shown: bool) {
    body.spawn((
        Node {
            display: if shown { Display::Flex } else { Display::None },
            flex_direction: FlexDirection::Row,
            flex_wrap: FlexWrap::Wrap,
            align_items: AlignItems::Center,
            column_gap: px(10),
            row_gap: px(8),
            padding: UiRect::axes(px(12), px(8)),
            border_radius: BorderRadius::all(px(8)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(colors::panel()),
        MetronomeSection,
    ))
    .with_children(|panel| {
        panel
            .spawn((
                Node {
                    width: px(48),
                    height: px(42),
                    border_radius: BorderRadius::all(px(6)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(colors::button()),
                Btn { color: colors::button(), hover: colors::button_hover() },
                bevy::picking::hover::Hovered::default(),
                ToggleButton,
                children![(Node { width: px(30), height: px(30), ..default() }, ImageNode::new(icons.metronome.clone()).with_color(colors::text()), Pickable::IGNORE)],
            ))
            .observe(|_: On<crate::nav::Chosen>, mut settings: ResMut<Settings>, mut round: Round| {
                settings.metronome = !settings.metronome;
                settings.save();
                round.metronome.on = settings.metronome;
                round.restart();
            });
        // The time signature and the beats of the bar, next to the metronome.
        panel.spawn(label(format!("{BEATS_PER_BAR}/4"), fonts.display(size::HEADING), colors::text()));
        panel.spawn(Node { flex_direction: FlexDirection::Row, column_gap: px(6), margin: UiRect::right(px(14)), ..default() }).with_children(|dots| {
            for beat in 0..BEATS_PER_BAR {
                let size = if beat == 0 { 18.0 } else { 14.0 };
                dots.spawn((
                    Node { width: px(size), height: px(size), border_radius: BorderRadius::MAX, align_self: AlignSelf::Center, ..default() },
                    BackgroundColor(colors::button()),
                    BeatDot(beat),
                    Pickable::IGNORE,
                ));
            }
        });
        // The tempo: − the slider +. The slider goes to 120% of the target (the difficulty's),
        // the target marked at 100%; a click or a drag on it sets the tempo.
        panel.spawn(label(if song { "Speed" } else { "Tempo" }, fonts.text(16.0), colors::dim()));
        panel.spawn(small_button("-", fonts)).observe(
            |_: On<crate::nav::Chosen>, mut round: Round, mut progress: ResMut<Progress>, settings: Res<Settings>| {
                let bpm = round.drill.bpm.saturating_sub(BPM_STEP);
                round.retempo(&mut progress, &settings, bpm);
            },
        );
        panel
            .spawn((
                Node { width: px(TEMPO_TRACK), height: px(22), border_radius: BorderRadius::all(px(4)), ..default() },
                BackgroundColor(colors::button()),
                TempoTrack,
            ))
            .with_children(|track| {
                track.spawn((
                    Node { width: percent(0), height: percent(100), border_radius: BorderRadius::all(px(4)), ..default() },
                    BackgroundColor(colors::accent().with_alpha(0.55)),
                    TempoFill,
                    Pickable::IGNORE,
                ));
                // The target, 100%.
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(100.0 / 1.2),
                        margin: UiRect::left(px(-1.5)),
                        width: px(3),
                        height: percent(100),
                        ..default()
                    },
                    BackgroundColor(colors::text()),
                    Pickable::IGNORE,
                ));
            })
            // A click: its place on the slider, from -0.5 at the left to 0.5 at the right.
            .observe(|click: On<PointerClick>, round: Round, progress: ResMut<Progress>, settings: Res<Settings>| {
                if let Some(at) = click.hit.position {
                    set_tempo_at(at.x + 0.5, round, progress, settings);
                }
            })
            // A drag: the pointer in the window against the slider.
            .observe(
                |drag: On<bevy::picking::events::PointerDrag>,
                 tracks: Query<(&ComputedNode, &UiGlobalTransform)>,
                 ui_scale: Res<UiScale>,
                 round: Round,
                 progress: ResMut<Progress>,
                 settings: Res<Settings>| {
                    let Ok((node, transform)) = tracks.get(drag.entity) else { return };
                    let scale = node.inverse_scale_factor();
                    let width = node.size().x * scale;
                    let left = transform.translation.x * scale - width / 2.0;
                    if width > 0.0 {
                        set_tempo_at((drag.pointer.position.x / ui_scale.0 - left) / width, round, progress, settings);
                    }
                },
            );
        panel.spawn(small_button("+", fonts)).observe(
            |_: On<crate::nav::Chosen>, mut round: Round, mut progress: ResMut<Progress>, settings: Res<Settings>| {
                let bpm = round.drill.bpm + BPM_STEP;
                round.retempo(&mut progress, &settings, bpm);
            },
        );
        panel.spawn((
            Node { min_width: px(170), ..default() },
            children![(label("", fonts.mono(16.0), colors::accent()), PanelText::Bpm)],
        ));
    });
}

/// The width of the tempo slider.
const TEMPO_TRACK: f32 = 300.0;

/// The tempo slider, its fill.
#[derive(Component)]
struct TempoTrack;
#[derive(Component)]
struct TempoFill;

/// The tempo at a place of the slider, 0 at its left and 1 at its right (120% of the target), in
/// steps of [`BPM_STEP`]; saved, the round starts again.
fn set_tempo_at(ratio: f32, mut round: Round, mut progress: ResMut<Progress>, settings: Res<Settings>) {
    let max = crate::guitar::tempo::max_bpm(round.drill.target) as f32;
    let bpm = ((ratio.clamp(0.0, 1.0) * max / BPM_STEP as f32).round() as u32) * BPM_STEP;
    if bpm != round.drill.bpm {
        round.retempo(&mut progress, &settings, bpm);
    }
}

#[allow(clippy::type_complexity)]
fn metronome_panel(
    drill: Res<Drill>,
    settings: Res<Settings>,
    metronome: Res<Metronome>,
    real: Res<Time<Real>>,
    mut texts: Query<(&PanelText, &mut Text)>,
    mut toggles: Query<(&mut Btn, &mut BackgroundColor), (With<ToggleButton>, Without<BeatDot>)>,
    mut dots: Query<(&BeatDot, &mut BackgroundColor), Without<ToggleButton>>,
    mut sections: Query<&mut Node, (With<MetronomeSection>, Without<TempoFill>)>,
    mut fills: Query<&mut Node, (With<TempoFill>, Without<MetronomeSection>)>,
) {
    let lit = metronome.ticking().then(|| metronome.beat_at(real.elapsed_secs_f64()) % BEATS_PER_BAR);
    // A beat lights up for the first third of its length.
    let fresh = metronome.ticking() && {
        let beat = metronome.beat_seconds() as f64;
        let into = real.elapsed_secs_f64() - metronome.beat_at(real.elapsed_secs_f64()) as f64 * beat;
        into.rem_euclid(beat) < beat / 3.0
    };
    for (dot, mut bg) in &mut dots {
        let color = match lit {
            Some(beat) if beat == dot.0 && fresh => {
                if dot.0 == 0 {
                    colors::accent()
                } else {
                    colors::ok()
                }
            }
            Some(_) => colors::button_hover(),
            None => colors::locked(),
        };
        if bg.0 != color {
            bg.0 = color;
        }
    }
    if !(drill.is_changed() || settings.is_changed() || metronome.is_changed()) {
        return;
    }
    for mut node in &mut sections {
        let display = if settings.metronome_panel { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
    for (mut btn, mut bg) in &mut toggles {
        btn.color = if settings.metronome { colors::selected() } else { colors::button() };
        btn.hover = btn.color.mix(&Color::WHITE, 0.12);
        bg.0 = btn.color;
    }
    let share = 100.0 * drill.bpm as f32 / drill.target.max(1) as f32;
    for mut node in &mut fills {
        let width = percent((share / 1.2).clamp(0.0, 100.0));
        if node.width != width {
            node.width = width;
        }
    }
    for (text, mut shown) in &mut texts {
        let value = match text {
            PanelText::Bpm if drill.song.is_some() => format!("{:>3}% of the score", drill.bpm),
            PanelText::Bpm => format!("{:>3} BPM, {:>3.0}%", drill.bpm, share),
        };
        if shown.0 != value {
            shown.0 = value;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn play(
    mut drill: ResMut<Drill>,
    mut heard: MessageReader<NoteHeard>,
    mut tapped: MessageReader<FretTapped>,
    time: Res<Time>,
    real: Res<Time<Real>>,
    settings: Res<Settings>,
    mut metronome: ResMut<Metronome>,
    mut progress: ResMut<Progress>,
    mut commands: Commands,
    (fonts, icons): (Res<Fonts>, Res<Icons>),
    roots: Query<Entity, With<DrillRoot>>,
    mut reference: MessageWriter<PlayNote>,
) {
    let now = time.elapsed_secs();
    // Paused, the notes wait for Enter; on the clock, nothing counts before GO.
    if drill.paused.is_some() || matches!(drill.clock, Clock::Waiting | Clock::CountIn { .. }) {
        heard.clear();
        tapped.clear();
        return;
    }
    // The answers: a note heard, or a place tapped.
    let mut answers: Vec<(bool, String)> = Vec::new();
    for note in heard.read() {
        let Some(step) = drill.current() else { break };
        let expected = drill.instrument.midi_at(step.position);
        // The previous note still ringing is not a mistake.
        let previous = drill.index.checked_sub(1).map(|i| drill.instrument.midi_at(drill.steps[i].position));
        let verdict = if drill.accepts(note.midi) {
            answers.push((true, String::new()));
            "right"
        } else if Some(note.midi) != previous {
            answers.push((false, format!("Heard {}, the note is {}", midi_name(note.midi), midi_name(expected))));
            "wrong"
        } else {
            "the note before, still ringing"
        };
        // In the log of the first minutes of the microphone, see [`crate::guitar::audio`].
        if drill.hits.len() + (drill.correct + drill.wrong) as usize <= 300 {
            crate::guitar::audio::mic_log(&format!(
                "  note {} ({:+.0} cents) for {} at step {}: {verdict}",
                midi_name(note.midi),
                note.cents,
                midi_name(expected),
                drill.index + 1
            ));
        }
    }
    for tap in tapped.read() {
        let Some(step) = drill.current() else { break };
        if tap.0 == step.position {
            answers.push((true, String::new()));
        } else {
            answers.push((
                false,
                format!(
                    "That is {}: string {} fret {}",
                    midi_name(drill.instrument.midi_at(tap.0)),
                    drill.instrument.strings() - tap.0.string,
                    tap.0.fret
                ),
            ));
        }
    }
    // On the clock: a right note marks its slot, the clock moves on (see [`run_clock`]); a
    // wrong one costs nothing more than the slot going by without the right one.
    if drill.timed() {
        for (correct, _) in answers {
            if drill.slot_hit || drill.current().is_none() {
                continue;
            }
            if !correct {
                drill.slipped = true;
                continue;
            }
            drill.slot_hit = true;
            drill.correct += 1;
            drill.hits.push(real.elapsed_secs());
            if let Clock::Running { start } = drill.clock {
                let outcome = drill.timed_outcome(real.elapsed_secs() - HEARING_DELAY - start);
                let i = drill.index;
                drill.mark(i, outcome);
            }
            drill.dirty = true;
        }
        return;
    }
    for (correct, feedback) in answers {
        if drill.current().is_none() {
            break;
        }
        drill.dirty = true;
        // A note played is not a wait: the hint and the pause start counting again.
        drill.waiting_since = now;
        drill.hinted = false;
        if !correct {
            drill.wrong += 1;
            drill.feedback = feedback;
            drill.slipped = true;
            continue;
        }
        drill.correct += 1;
        let (i, outcome) = (drill.index, if drill.slipped { Outcome::Retouched } else { Outcome::Right });
        drill.mark(i, outcome);
        drill.slipped = false;
        drill.started.get_or_insert(now);
        // The finger stays up while its note sounds.
        let (finger, length) = (drill.steps[drill.index].finger, drill.note_seconds(drill.index));
        drill.held = Some((finger, now + length));
        if metronome.on {
            drill.hits.push(real.elapsed_secs());
        }
        drill.index += 1;
        drill.waiting_since = now;
        drill.hinted = false;
        drill.feedback.clear();
        // The next note to play, heard first, to train the ear.
        if settings.reference_notes
            && let Some(next) = drill.current()
        {
            reference.write(PlayNote { midi: drill.instrument.midi_at(next.position), delay: 0.0 });
        }
        if drill.index == drill.steps.len() {
            drill.ended = Some(now);
            finish(&mut drill, now, &settings, &mut metronome, &mut progress, &mut commands, (&fonts, &icons), &roots);
        }
    }
}

/// The clock of a round with the metronome: the count-in, then the slots going by. A slot that
/// closes without its note is missed; too many misses end the round as failed. The reference
/// notes sound at their time when they are on.
#[allow(clippy::too_many_arguments)]
fn run_clock(
    mut drill: ResMut<Drill>,
    (time, real): (Res<Time>, Res<Time<Real>>),
    settings: Res<Settings>,
    mut metronome: ResMut<Metronome>,
    mut progress: ResMut<Progress>,
    mut commands: Commands,
    (fonts, icons): (Res<Fonts>, Res<Icons>),
    roots: Query<Entity, With<DrillRoot>>,
    mut reference: MessageWriter<PlayNote>,
) {
    if drill.paused.is_some() || drill.ended.is_some() {
        return;
    }
    let now = real.elapsed_secs();
    let beat = 60.0 / drill.metronome_bpm().max(1) as f32;
    match drill.clock {
        Clock::CountIn { start } if now - start >= COUNT_IN_BEATS * beat => {
            drill.clock = Clock::Running { start: start + COUNT_IN_BEATS * beat };
            drill.started = Some(time.elapsed_secs());
            drill.dirty = true;
        }
        Clock::Running { start } => {
            let t = now - start;
            while drill.next_reference < drill.steps.len() && t >= drill.offsets[drill.next_reference] {
                if settings.reference_notes {
                    let midi = drill.instrument.midi_at(drill.steps[drill.next_reference].position);
                    reference.write(PlayNote { midi, delay: 0.0 });
                }
                drill.next_reference += 1;
            }
            while drill.index < drill.steps.len() && t >= drill.slot_end(drill.index) {
                if !drill.slot_hit {
                    drill.missed += 1;
                    drill.wrong += 1;
                    let i = drill.index;
                    drill.mark(i, Outcome::Missed);
                }
                drill.index += 1;
                drill.slot_hit = false;
                drill.slipped = false;
                drill.dirty = true;
            }
            let failed = drill.missed > drill.misses_allowed();
            if failed || drill.index == drill.steps.len() {
                let virtual_now = time.elapsed_secs();
                drill.failed = failed;
                drill.ended = Some(virtual_now);
                finish(&mut drill, virtual_now, &settings, &mut metronome, &mut progress, &mut commands, (&fonts, &icons), &roots);
            }
        }
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn finish(
    drill: &mut Drill,
    now: f32,
    settings: &Settings,
    metronome: &mut Metronome,
    progress: &mut Progress,
    commands: &mut Commands,
    (fonts, icons): (&Fonts, &Icons),
    roots: &Query<Entity, With<DrillRoot>>,
) {
    let accuracy = drill.accuracy();
    let speed = drill.notes_per_minute(now);
    let in_time = drill.in_time(settings.notes_per_beat).filter(|_| metronome.on);
    let key = settings.instrument().key();
    let record = progress.of(&key).exercises.entry(drill.exercise.key.clone()).or_default();
    // The last round of this drill, for the arrows under the results.
    let before = (record.plays > 0).then_some((record.last_notes_per_minute, record.last_accuracy));
    let earned = if drill.failed { 0 } else { stars(accuracy) };
    record.difficulty = crate::difficulty::current();
    record.plays += 1;
    record.done |= earned > 0;
    record.best_accuracy = record.best_accuracy.max(accuracy);
    record.best_notes_per_minute = record.best_notes_per_minute.max(speed);
    record.last_accuracy = accuracy;
    record.last_notes_per_minute = speed;
    record.last_played = now_unix_seconds();
    let played_bpm = drill.bpm;
    // The clicks of the round, in BPM: for a song its percent of the score's tempo.
    let clicks_bpm = drill.metronome_bpm();
    let change = in_time.map(|in_time| after_round(record, accuracy >= goal() && in_time >= TIMING_GOAL));
    if matches!(change, Some(TempoChange::Faster(_) | TempoChange::TargetReached(_))) {
        let npm = if drill.song.is_some() { speed.round() as u32 } else { played_bpm * settings.notes_per_beat as u32 };
        record.best_clean_npm = record.best_clean_npm.max(npm);
    }
    (drill.bpm, drill.target) = tempo_of(record);
    let failed_line = drill.failed.then(|| format!("Too many notes missed: {} of {}, the round stopped", drill.missed, drill.steps.len()));
    let kind = match drill.song {
        Some(_) => "Songs",
        None => drill.catalog.section_of(&drill.exercise.key).map_or("", |s| s.name()),
    }
    .to_string();
    let seconds = drill.started.map_or(0.0, |start| now - start);
    progress.log_round(
        crate::guitar::practice::Session {
            finished_at: now_unix_seconds(),
            key: drill.exercise.key.clone(),
            kind,
            accuracy,
            notes_per_minute: speed,
            in_time,
            seconds,
        },
        earned > 0,
    );
    progress.save();
    // The next round at the new tempo; the clicks stop until it starts.
    metronome.bpm = drill.metronome_bpm();
    metronome.running = false;
    drill.notice = match change {
        Some(TempoChange::Slower(bpm)) => Some((format!("Slower, {bpm} BPM: two rounds under the goal"), colors::bad())),
        Some(TempoChange::Faster(bpm)) => Some((format!("Faster, {bpm} BPM: a clean round"), colors::ok())),
        _ => None,
    };
    let instrument_progress = progress.of(&key).clone();
    drill.next = drill.catalog.next_unlocked(&drill.exercise.key, &instrument_progress).map(|e| e.key.clone());
    drill.earned = earned;
    // What kept the round from being clean: the notes right, or the notes in time.
    let short = {
        let mut short = Vec::new();
        if accuracy < goal() {
            short.push(format!("{}% right, {}% needed", (accuracy * 100.0).floor(), (goal() * 100.0).round()));
        }
        if let Some(in_time) = in_time.filter(|t| *t < TIMING_GOAL) {
            short.push(format!("{}% in time, {}% needed", (in_time * 100.0).floor(), (TIMING_GOAL * 100.0).round()));
        }
        short.join(" and ")
    };
    let tempo_line = match change {
        Some(TempoChange::Faster(bpm)) => Some(format!("Clean and in time: the next round at {bpm} BPM")),
        Some(TempoChange::TargetReached(bpm)) => Some(format!("Clean at {bpm} BPM, the target or past it: up to 120% under the gear")),
        Some(TempoChange::Again(bpm)) => Some(format!("Not clean yet ({short}): once more at {bpm} BPM")),
        Some(TempoChange::Slower(bpm)) => Some(format!("Two rounds not clean ({short}): slower, {bpm} BPM")),
        None => None,
    };
    // The results as in the typing exercises: the title and the grade, the numbers in columns
    // with how they went since the last round, the accuracy against the goal.
    let tone = if earned > 0 { crate::guitar::ui::star_color(earned) } else { colors::text() };
    let mut columns: Vec<(String, Option<f32>, &str)> = vec![
        // The tempo played; without the metronome there is none, the speed instead.
        if metronome.on { (format!("{clicks_bpm} BPM"), None, "") } else { (format!("{speed:.0} notes/min"), before.map(|(npm, _)| speed - npm), "") },
        (format!("{}% accuracy", (accuracy * 100.0).floor()), before.map(|(_, acc)| 100.0 * (accuracy - acc)), "%"),
    ];
    if let Some(in_time) = in_time {
        columns.push((format!("{}% in time", (in_time * 100.0).floor()), None, ""));
    }
    let pass = crate::guitar::exercises::star_accuracy(crate::guitar::exercises::STAR_ACCURACY[0], crate::difficulty::current());
    let (fill, mark) = accuracy_line(accuracy, pass);
    let title = format!("{} complete", drill.title);
    let Some(root) = roots.iter().next() else { return };
    commands.entity(root).with_children(|root| {
        root.spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.6)),
            Summary,
        ))
        // No buttons, as in the typing exercises: Enter or a click goes on, F5 plays it again.
        .observe(|_: On<PointerClick>, mut round: Round, mut selected: ResMut<SelectedLevel>, mut state: ResMut<NextState<Screen>>| {
            go_on(&mut round, &mut selected, &mut state);
        })
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(12),
                        padding: UiRect::axes(px(24), px(20)),
                        border_radius: BorderRadius::all(px(12)),
                        width: px(600),
                        max_width: percent(94),
                        ..default()
                    },
                    BackgroundColor(colors::panel()),
                ))
                .with_children(|panel| {
                    if earned > 0 {
                        panel.spawn(label(title, fonts.bold(22.0), tone));
                        panel.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(10), ..default() }).with_children(
                            |grade| {
                                crate::guitar::ui::spawn_stars(grade, earned, 30.0, icons);
                                grade.spawn(label(["Good", "Great", "Legendary"][(earned - 1) as usize], fonts.bold(24.0), tone));
                            },
                        );
                    }
                    panel.spawn(Node { width: percent(100), flex_direction: FlexDirection::Row, ..default() }).with_children(|row| {
                        for (value, trend, unit) in &columns {
                            row.spawn(Node {
                                flex_basis: px(0),
                                flex_grow: 1.0,
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::Center,
                                row_gap: px(2),
                                ..default()
                            })
                            .with_children(|column| {
                                column.spawn(label(value.clone(), fonts.bold(20.0), colors::text()));
                                if let Some(diff) = trend {
                                    let diff = if diff.abs() < 0.05 { 0.0 } else { *diff };
                                    // The fonts of the guitar have no ▲ ▼: the sign and the color tell.
                                    let color = if diff > 0.5 {
                                        colors::ok()
                                    } else if diff < -0.5 {
                                        colors::bad()
                                    } else {
                                        colors::dim()
                                    };
                                    column.spawn(label(format!("{diff:+.1}{unit} since the last round"), fonts.text(13.0), color));
                                }
                            });
                        }
                    });
                    // The accuracy line: green from the goal on, red under it, the goal marked.
                    panel
                        .spawn((Node { width: percent(100), height: px(14), align_items: AlignItems::Center, ..default() }, Pickable::IGNORE))
                        .with_children(|line| {
                            line.spawn((
                                Node { width: percent(100), height: px(6), border_radius: BorderRadius::all(px(3)), ..default() },
                                BackgroundColor(colors::button()),
                                children![(
                                    Node { width: percent(fill), height: percent(100), border_radius: BorderRadius::all(px(3)), ..default() },
                                    BackgroundColor(if earned > 0 { colors::ok() } else { colors::bad() }),
                                )],
                            ));
                            line.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    left: percent(mark),
                                    width: px(2),
                                    height: percent(100),
                                    margin: UiRect::left(px(-1)),
                                    ..default()
                                },
                                BackgroundColor(colors::text()),
                            ));
                        });
                    if let Some(failed_line) = failed_line {
                        panel.spawn(label(failed_line, fonts.bold(17.0), colors::bad()));
                    }
                    if let Some(tempo_line) = tempo_line {
                        panel.spawn(label(tempo_line, fonts.text(16.0), colors::dim()));
                    }
                });
        });
    });
}

/// How far the fill and the mark of the goal go on the accuracy line, in percents: it starts 20
/// points under the goal, on a line from 0 a miss by little would not show (as in the typing
/// exercises).
fn accuracy_line(accuracy: f32, goal: f32) -> (f32, f32) {
    let start = (goal - 0.2).max(0.0);
    let at = |value: f32| (100.0 * (value - start) / (1.0 - start)).clamp(0.0, 100.0);
    (at(accuracy), at(goal))
}

/// Space or Enter pauses the round and goes on (Space also starts a round on the clock); at the end it goes to the next level, or plays the
/// round again when it did not pass. F5 starts the round again, as in the typing exercises.
fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut restart: MessageReader<crate::guitar::ui::RestartDrill>,
    mut steps: MessageReader<crate::guitar::ui::StepDrill>,
    (settings, app_progress): (Res<Settings>, Res<crate::progress::Progress>),
    mut progress: ResMut<Progress>,
    mut round: Round,
    mut selected: ResMut<SelectedLevel>,
    mut state: ResMut<NextState<Screen>>,
) {
    // ‹ ›: the lesson before or after on the page; one ahead only when the lessons are not
    // locked, as in the typing.
    if let Some(step) = steps.read().last() {
        let catalog = &round.drill.catalog;
        let key = settings.instrument().key();
        let record = progress.get(&key).cloned().unwrap_or_default();
        if let Some(to) = catalog.neighbor(&round.drill.exercise.key, step.forward).cloned() {
            let open = catalog.is_unlocked(&to.key, &record);
            if open || !app_progress.lock_lessons {
                if !open {
                    progress.of(&key).unlocked.insert(to.key.clone());
                    progress.save();
                }
                selected.0 = to.key;
                state.set(Screen::Drill);
            }
        }
        return;
    }
    if restart.read().count() > 0 || keys.just_pressed(KeyCode::F5) {
        round.restart();
        return;
    }
    // Space starts a round on the clock: two bars of clicks first. In the count-in it stops
    // them; in the round it pauses and goes on, as Enter.
    let space = keys.just_pressed(KeyCode::Space);
    if space && matches!(round.drill.clock, Clock::CountIn { .. }) {
        round.drill.clock = Clock::Waiting;
        round.drill.dirty = true;
        round.metronome.running = false;
        return;
    }
    if space && round.drill.clock == Clock::Waiting {
        let now = round.real.elapsed_secs();
        let drill = &mut *round.drill;
        drill.offsets = drill.compute_offsets();
        drill.clock = Clock::CountIn { start: now };
        drill.dirty = true;
        round.metronome.bpm = drill.metronome_bpm();
        round.metronome.restart(now as f64);
        return;
    }
    let enter = keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::NumpadEnter);
    if !enter && !space {
        return;
    }
    let (now, real) = (round.time.elapsed_secs(), round.real.elapsed_secs());
    // The results go on with Enter only: a Space kept down from the round does not skip them.
    if round.drill.ended.is_some() && !enter {
        return;
    }
    if round.drill.ended.is_some() {
        go_on(&mut round, &mut selected, &mut state);
        return;
    }
    let drill = &mut *round.drill;
    if drill.paused.is_some() {
        drill.resume(now, real, &mut round.metronome);
    } else {
        drill.pause(now, real, &mut round.metronome);
    }
}

/// After the results: the next level when the round passed and one is open, else the round again.
fn go_on(round: &mut Round, selected: &mut SelectedLevel, state: &mut NextState<Screen>) {
    match round.drill.next.clone().filter(|_| round.drill.earned > 0) {
        Some(next) => {
            selected.0 = next;
            state.set(Screen::Drill);
        }
        None => round.restart(),
    }
}

/// The hint after the hint delay without a note, the pause after [`PAUSE_AFTER`] in the middle
/// of a round; the change of tempo told at the start of a round goes away.
fn idle(mut drill: ResMut<Drill>, time: Res<Time>, real: Res<Time<Real>>, settings: Res<Settings>, mut metronome: ResMut<Metronome>) {
    if drill.paused.is_some() {
        return;
    }
    let now = time.elapsed_secs();
    let waited = now - drill.waiting_since;
    if drill.current().is_some() && !drill.hinted && waited > settings.hint_delay {
        drill.hinted = true;
        drill.dirty = true;
    }
    // On the clock the round goes on, the slots go by: no pause for a wait.
    if !drill.timed() && drill.playing() && waited >= PAUSE_AFTER {
        drill.pause(now, real.elapsed_secs(), &mut metronome);
    }
    if drill.notice_until > 0.0 && now >= drill.notice_until {
        drill.notice_until = 0.0;
        drill.dirty = true;
    }
}

/// The top bar hides while a round is played, keeping its place so nothing moves, as the
/// toolbar of the typing; the pointer near the top brings it back.
fn hide_top_bar(drill: Res<Drill>, window: Single<&Window>, mut bars: Query<&mut Visibility, With<crate::guitar::ui::TopBar>>) {
    let near_top = window.cursor_position().is_some_and(|p| p.y <= 56.0);
    let wanted = if drill.playing() && drill.paused.is_none() && !near_top { Visibility::Hidden } else { Visibility::Inherited };
    for mut visibility in &mut bars {
        if *visibility != wanted {
            *visibility = wanted;
        }
    }
}

/// The finger up on the hand: the one of the note sounding for its length, then the one of the
/// next note.
fn hand_target(drill: Res<Drill>, time: Res<Time>, mut fretting: ResMut<crate::hands::FrettingTarget>) {
    let now = time.elapsed_secs();
    let finger = match drill.held {
        Some((finger, until)) if now < until && drill.paused.is_none() => Some(finger),
        _ => drill.current().map(|s| s.finger),
    }
    .filter(|f| (1..=4).contains(f));
    if fretting.0 != finger {
        fretting.0 = finger;
    }
}

/// "Press Space to start", then "Ready..." for the first bar of clicks, "Set..." for the second,
/// "GO" on the first beat of the round.
fn show_countdown(drill: Res<Drill>, real: Res<Time<Real>>, mut texts: Query<(&mut Text, &mut TextColor), With<Countdown>>) {
    let now = real.elapsed_secs();
    let beat = 60.0 / drill.metronome_bpm().max(1) as f32;
    let (text, color) = match drill.clock {
        _ if drill.ended.is_some() || drill.paused.is_some() => ("", colors::accent()),
        Clock::Waiting => ("Press Space to start", colors::dim()),
        Clock::CountIn { start } if now - start < BEATS_PER_BAR as f32 * beat => ("Ready...", colors::retouched()),
        Clock::CountIn { .. } => ("Set...", colors::retouched()),
        Clock::Running { start } if now - start < beat => ("GO", colors::correct()),
        _ => ("", colors::accent()),
    };
    for (mut shown, mut shown_color) in &mut texts {
        if shown.0 != text {
            shown.0 = text.to_string();
        }
        if shown_color.0 != color {
            shown_color.0 = color;
        }
    }
}

/// The speaker of the top bar lit while the notes sound, as the metronome's button.
fn show_play_notes(settings: Res<Settings>, added: Query<(), Added<crate::guitar::ui::PlayNotesButton>>, mut buttons: Query<(&mut Btn, &mut BackgroundColor), With<crate::guitar::ui::PlayNotesButton>>) {
    if !settings.is_changed() && added.is_empty() {
        return;
    }
    for (mut btn, mut bg) in &mut buttons {
        btn.color = if settings.reference_notes { colors::selected() } else { colors::button() };
        btn.hover = btn.color.mix(&Color::WHITE, 0.12);
        bg.0 = btn.color;
    }
}

fn show_pause(drill: Res<Drill>, mut overlays: Query<&mut Node, With<PauseOverlay>>) {
    if !drill.is_changed() {
        return;
    }
    for mut node in &mut overlays {
        let display = if drill.paused.is_some() { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
    }
}

fn show_progress(drill: Res<Drill>, mut fills: Query<&mut Node, With<ProgressFill>>) {
    if !drill.is_changed() {
        return;
    }
    let done = 100.0 * drill.index as f32 / drill.steps.len().max(1) as f32;
    for mut node in &mut fills {
        if node.width != percent(done) {
            node.width = percent(done);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render(
    mut drill: ResMut<Drill>,
    mut commands: Commands,
    fonts: Res<Fonts>,
    settings: Res<Settings>,
    metronome: Res<Metronome>,
    tabs: Query<Entity, With<TabView>>,
    scores: Query<(Entity, &ScoreView)>,
    mut texts: ParamSet<(
        Query<(&mut Text, &Hud)>,
        Query<&mut Text, With<NoteBig>>,
        Query<&mut Text, With<Countdown>>,
        Query<&mut Text, With<NoteBig>>,
    )>,
    mut expected: ResMut<Expected>,
) {
    if !drill.dirty {
        return;
    }
    drill.dirty = false;
    let current = drill.current();
    *expected = Expected { midi: current.map(|s| drill.instrument.midi_at(s.position)), position: current.map(|s| s.position) };
    if let Ok(tab) = tabs.single() {
        draw_tab(&mut commands, tab, &drill, &fonts);
    }
    // The same columns on the score: the notes played in gray, the current one in the color of
    // its finger, the next ones in ink.
    if let Ok(score) = scores.single() {
        let window = drill.window();
        let start = window.start;
        let columns: Vec<Option<ScoreNote>> = window
            .map(|i| {
                let step = drill.steps.get(i)?;
                // A note played wears how it went, as a character typed.
                let color = match (drill.outcome(i), i.cmp(&drill.index)) {
                    (Some(outcome), _) => outcome.color(),
                    (None, std::cmp::Ordering::Less) => colors::played(),
                    (None, std::cmp::Ordering::Equal) => colors::finger(step.finger as usize),
                    (None, std::cmp::Ordering::Greater) => colors::ink(),
                };
                Some(ScoreNote {
                    note: written(&drill.instrument, step),
                    value: drill.value(i, settings.notes_per_beat),
                    color,
                    bar_before: drill.bar_before(i),
                })
            })
            .collect();
        let current_column = (drill.index < drill.steps.len()).then(|| drill.index - start);
        draw_score(&mut commands, score, GUTTER, &columns, current_column, current_bg(), &fonts);
    }
    let sounding = current.map(|step| step.note.unwrap_or_else(|| Spelled::from_midi(drill.instrument.midi_at(step.position), false)));
    let big = sounding.map(|n| n.full_name()).unwrap_or_default();
    for mut text in &mut texts.p3() {
        text.0 = big.clone();
    }
    let in_time = drill.in_time(settings.notes_per_beat).filter(|_| metronome.on);
    for (mut text, hud) in &mut texts.p0() {
        text.0 = match hud {
            Hud::Right => {
                if drill.correct + drill.wrong == 0 {
                    "-".to_string()
                } else {
                    percent_text(drill.accuracy())
                }
            }
            Hud::InTime => in_time.map_or("-".to_string(), percent_text),
        };
    }
}

/// The background of the current column of the tablature and the score.
fn current_bg() -> Color {
    colors::paper().mix(&colors::selected(), 0.4)
}


/// The tablature around the current note: the highest string on top, the frets to play in order
/// in the colors of the fingers, the notes played in gray. A tap on a note plays it.
fn draw_tab(commands: &mut Commands, tab: Entity, drill: &Drill, fonts: &Fonts) {
    commands.entity(tab).despawn_children();
    let window = drill.window();
    let (start, end) = (window.start, window.end);
    let strings = drill.instrument.strings();
    let line = colors::ink().with_alpha(0.45);
    commands.entity(tab).with_children(|tab| {
        for string in (0..strings).rev() {
            tab.spawn(Node { width: percent(100), flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: px(TAB_ROW), ..default() })
                .with_children(|row| {
                    row.spawn((
                        Node { width: px(GUTTER), flex_shrink: 0.0, ..default() },
                        Pickable::IGNORE,
                        children![label(drill.instrument.string_label(string), fonts.text(14.0), colors::ink().with_alpha(0.7))],
                    ));
                    for i in start..end {
                        let step = drill.steps.get(i).filter(|_| i < end);
                        let on_string = step.filter(|s| s.position.string == string);
                        // The current column stands out, its number in the same color so the line
                        // only breaks for the digits.
                        let bg = if i == drill.index { current_bg() } else { colors::paper() };
                        let mut cell = row.spawn((
                            Node {
                                flex_grow: 1.0,
                                flex_basis: px(0),
                                // The bar lines, as on the score under it.
                                border: UiRect::left(px(if drill.bar_before(i) { 2.0 } else { 0.0 })),
                                height: percent(100),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(bg),
                            BorderColor::all(colors::ink()),
                        ));
                        cell.with_children(|cell| {
                            // The string line.
                            cell.spawn((
                                Node {
                                    position_type: PositionType::Absolute,
                                    width: percent(100),
                                    height: px(1),
                                    top: percent(50),
                                    ..default()
                                },
                                BackgroundColor(line),
                                Pickable::IGNORE,
                            ));
                            if let Some(step) = on_string {
                                let color = match drill.outcome(i) {
                                    Some(outcome) => outcome.color(),
                                    None if i < drill.index => colors::played(),
                                    None => colors::finger(step.finger as usize),
                                };
                                cell.spawn((
                                    Node { padding: UiRect::horizontal(px(3)), ..default() },
                                    BackgroundColor(bg),
                                    Pickable::IGNORE,
                                    children![label(step.position.fret.to_string(), fonts.display(size::TITLE), color)],
                                ));
                            }
                        });
                        if let Some(step) = on_string {
                            let position = step.position;
                            cell.observe(move |_: On<PointerClick>, mut tapped: MessageWriter<FretTapped>| {
                                tapped.write(FretTapped(position));
                            });
                        }
                    }
                });
        }
    });
}
