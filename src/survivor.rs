//! Survivor: words walk from the edges of the screen to the player in the middle, who types
//! them and presses Enter to shoot them down. Two games: the marine of the touch typing
//! (English words) and the ink warrior of the hanzi (hanzi words, answered in pinyin).
//!
//! **The rules are written in `docs/survivor.md`**: the screen (the zones where no word may
//! appear), the play, the pace and the records. Change them there first. The numbers of the
//! pace are per difficulty in [`crate::difficulty`].
//!
//! The game is the panel [`Panel::Survivor`]: while it is open the other exercises get no
//! keys, this module reads the keyboard itself.
use bevy::asset::RenderAssetUsages;
use bevy::feathers::theme::UiTheme;
use bevy::feathers::tokens as feathers_tokens;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use serde::{Deserialize, Serialize};
use bevy::color::Mix;
use tiny_skia::{FillRule, LineCap, Paint, PathBuilder, Pixmap, Rect as SkRect, Stroke, Transform};

use crate::difficulty::{self, Difficulty};
use crate::lessons::Grade;
use crate::progress::Progress;
use crate::theme::tokens;
use crate::ui::Panel;

/// The two games.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Kind {
    /// The marine, English words.
    #[default]
    Typing,
    /// The ink warrior, hanzi words typed in pinyin.
    Hanzi,
}

impl Kind {
    pub fn hero(self) -> &'static str {
        match self {
            Kind::Typing => "marine",
            Kind::Hanzi => "ink warrior",
        }
    }
}

/// A game over, kept in [`Progress::survivor`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub kind: Kind,
    /// The seconds survived.
    pub seconds: f64,
    /// The words shot down.
    pub words: u32,
    pub difficulty: Difficulty,
    /// Seconds since the UNIX epoch.
    pub finished_at: u64,
}

/// The records kept per game, the longest ones.
const MAX_RECORDS: usize = 20;

/// The seconds survived of each grade, rule 18: Good, Great, Legendary.
pub const GRADE_SECONDS: [f64; 3] = [60.0, 180.0, 300.0];

/// The grade of a time survived.
pub fn grade(seconds: f64) -> Option<Grade> {
    [Grade::Legendary, Grade::Great, Grade::Good].into_iter().zip(GRADE_SECONDS.iter().rev()).find(|(_, s)| seconds >= **s).map(|(g, _)| g)
}

/// The best record of a game.
pub fn best(progress: &Progress, kind: Kind) -> Option<&Record> {
    progress.survivor.iter().filter(|r| r.kind == kind).max_by(|a, b| a.seconds.total_cmp(&b.seconds))
}

/// Adds a record, the longest [`MAX_RECORDS`] of its game stay.
fn keep(records: &mut Vec<Record>, record: Record) {
    records.push(record);
    records.sort_by(|a, b| b.seconds.total_cmp(&a.seconds));
    let mut seen = [0usize; 2];
    records.retain(|r| {
        let n = &mut seen[r.kind as usize];
        *n += 1;
        *n <= MAX_RECORDS
    });
}

/// "2:31".
pub fn clock(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

// The rules of the screen, see `docs/survivor.md`.

/// The player on the screen, in logical pixels: small, the room is for the words.
const HERO_PX: f32 = 40.0;
/// The size of the words, against their first drawing (1.0).
const SCALE: f32 = 0.9;
/// The player is hit when a word comes this close, in logical pixels: around the player.
const PLAYER_RADIUS: f32 = 26.0;
/// The shield and the health, full.
const FULL: f32 = 100.0;
/// A word that reaches the player takes this much shield, then health.
const DAMAGE: f32 = 25.0;
/// Rule 12: the shield comes back this long after the last hit.
const SHIELD_DELAY: f32 = 3.0;
/// The shots fly this fast, the second this long after the first.
const SHOT_SPEED: f32 = 1500.0;
const SECOND_SHOT: f32 = 0.08;
/// The words appear this far inside the edges.
const EDGE_INSET: Vec2 = Vec2::new(70.0, 40.0);
/// The size of a word on the screen, for the no-spawn zones: per letter (or hanzi) and around.
const LETTER_WIDTH: f32 = 13.0 * SCALE;
const HANZI_WIDTH: f32 = 30.0 * SCALE;
const WORD_PADDING: Vec2 = Vec2::new(28.0 * SCALE, 40.0 * SCALE);
/// A game over waits this long before Enter starts the next one: the Enter of the last word
/// does not.
const OVER_GRACE: f32 = 0.8;

/// Rule 5, the zones of the screen where no word appears, from the size of the arena: the rate
/// at the top in the middle, the bars at the top right, the input box at the bottom in the
/// middle. Each one is larger than what it holds, a margin around.
pub fn no_spawn(size: Vec2) -> [Rect; 3] {
    [
        Rect::from_center_size(Vec2::new(size.x / 2.0, 55.0), Vec2::new(340.0, 130.0)),
        Rect::from_corners(Vec2::new(size.x - 320.0, 0.0), Vec2::new(size.x, 140.0)),
        Rect::from_center_size(Vec2::new(size.x / 2.0, size.y - 55.0), Vec2::new(560.0, 140.0)),
    ]
}

/// The box of a word of `width` centered at `at`.
fn word_box(at: Vec2, width: f32) -> Rect {
    Rect::from_center_size(at, Vec2::new(width, 0.0) + WORD_PADDING)
}

/// Rule 6: a place near an edge for a word of `width`, out of the no-spawn zones, in the
/// coordinates of the arena (from its top left). `roll` gives numbers in [0, 1).
fn spawn_point(size: Vec2, width: f32, mut roll: impl FnMut() -> f32) -> Vec2 {
    let zones = no_spawn(size);
    let (lo, hi) = (EDGE_INSET, size - EDGE_INSET);
    for _ in 0..64 {
        // Along the edges, each one in its share of the perimeter.
        let (w, h) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
        let along = roll() * 2.0 * (w + h);
        let point = if along < w {
            Vec2::new(lo.x + along, lo.y)
        } else if along < 2.0 * w {
            Vec2::new(lo.x + along - w, hi.y)
        } else if along < 2.0 * w + h {
            Vec2::new(lo.x, lo.y + along - 2.0 * w)
        } else {
            Vec2::new(hi.x, lo.y + along - 2.0 * w - h)
        };
        let shape = word_box(point, width);
        if zones.iter().all(|zone| zone.intersect(shape).is_empty()) {
            return point;
        }
    }
    // A window too small for the zones: the left edge, in the middle.
    Vec2::new(lo.x, size.y / 2.0)
}

/// What the player types, lowercase letters: the hanzi words in pinyin without the tones.
fn answer_of(text: &str) -> String {
    crate::hanzi::data::toneless(text)
}

/// A word to shoot down: what it shows and what to type.
#[derive(Debug, Clone, PartialEq, Default)]
struct Word {
    shown: String,
    answer: String,
    /// Freshly learned: of the last lesson passed, or one of the last hanzi learned. Thrown at
    /// [`difficulty::SURVIVOR_NEW_SHARE`], see rule 20 of `docs/survivor.md`.
    fresh: bool,
    /// The pinyin with its tones, under the hanzi when the difficulty reveals it
    /// ([`difficulty::SURVIVOR_PINYIN_REVEAL`]).
    pinyin: Option<String>,
}

impl Foe {
    /// The pinyin under a hanzi word: always on Novice, once the word has come close on Normal,
    /// never on Hard ([`difficulty::SURVIVOR_PINYIN_REVEAL`]).
    fn pinyin_shown(&self, difficulty: Difficulty) -> bool {
        match difficulty::SURVIVOR_PINYIN_REVEAL[difficulty.index()] {
            Some(share) => self.word.pinyin.is_some() && self.pos.length() <= share * self.from,
            None => false,
        }
    }
}

/// A word on the screen.
#[derive(Debug, Clone)]
struct Foe {
    id: u64,
    word: Word,
    /// From the player, in logical pixels, y down.
    pos: Vec2,
    /// How far it started from the player.
    from: f32,
    speed: f32,
    /// A shot is on its way: it stops.
    targeted: bool,
    entity: Option<Entity>,
}

#[derive(Debug, Clone)]
struct Shot {
    pos: Vec2,
    target: u64,
    /// The last place of its word, if the word is gone.
    aim: Vec2,
    delay: f32,
    entity: Option<Entity>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum State {
    #[default]
    Off,
    Playing,
    Paused,
    Over,
}

/// The game being played.
#[derive(Resource, Default)]
pub struct Game {
    pub kind: Kind,
    pub state: State,
    difficulty: Difficulty,
    /// The seconds survived.
    pub elapsed: f32,
    pub health: f32,
    pub shield: f32,
    since_hit: f32,
    /// The red of a hit on the player, then of a wrong word on the box, fading.
    hurt: f32,
    wrong: f32,
    pub input: String,
    foes: Vec<Foe>,
    shots: Vec<Shot>,
    next_spawn: f32,
    next_id: u64,
    pub words: u32,
    /// The angle the player faces, clockwise from the right.
    aim: f32,
    pool: Vec<Word>,
    /// The arena, in logical pixels.
    size: Vec2,
    over_for: f32,
    /// The best time before this game, for the game over.
    best_before: Option<f64>,
}

impl Game {
    /// Rule 14: the words per minute the words come at.
    pub fn rate(&self) -> f64 {
        difficulty::SURVIVOR_WPM[self.difficulty.index()] + (self.elapsed / difficulty::SURVIVOR_RAMP_SECONDS).floor() as f64
    }

    /// Rule 16: the longest word now, letters (or hanzi).
    fn longest(&self) -> usize {
        match self.kind {
            Kind::Typing => (3 + (self.elapsed / 30.0) as usize).min(difficulty::SURVIVOR_MAX_WORD[self.difficulty.index()]),
            Kind::Hanzi => (1 + (self.elapsed / 60.0) as usize).min(4),
        }
    }

    fn start(&mut self, kind: Kind, difficulty: Difficulty, pool: Vec<Word>, best_before: Option<f64>) {
        *self = Game {
            kind,
            state: State::Playing,
            difficulty,
            health: FULL,
            shield: FULL / 2.0,
            pool,
            size: self.size,
            next_spawn: 1.0,
            best_before,
            ..default()
        };
    }

    /// The next word, of the lengths of the moment.
    /// The share of the words thrown that are fresh now: the difficulty's, reached after the
    /// ramp.
    fn new_share(&self) -> f32 {
        difficulty::SURVIVOR_NEW_SHARE[self.difficulty.index()] * (self.elapsed / difficulty::SURVIVOR_NEW_SHARE_RAMP).clamp(0.0, 1.0)
    }

    /// Rule 20: a fresh word by the share, else a known one; of the lengths of the moment, not
    /// on the screen. `roll` in [0, 1).
    fn pick(&self, roll: f32) -> Option<Word> {
        let longest = self.longest();
        let length = |w: &Word| w.shown.chars().count();
        let shortest = match self.kind {
            Kind::Typing => longest.saturating_sub(3).max(2),
            Kind::Hanzi => 1,
        };
        let on_screen = |w: &Word| self.foes.iter().any(|f| f.word.answer == w.answer);
        let fits: Vec<&Word> = self.pool.iter().filter(|w| (shortest..=longest).contains(&length(w)) && !on_screen(w)).collect();
        let fits = if fits.is_empty() { self.pool.iter().collect() } else { fits };
        // One roll decides fresh or known and picks within: the rest of it is uniform again.
        let share = self.new_share();
        let (fresh, roll) = if roll < share { (true, roll / share.max(1e-6)) } else { (false, (roll - share) / (1.0 - share).max(1e-6)) };
        let of_kind: Vec<&&Word> = fits.iter().filter(|w| w.fresh == fresh).collect();
        let of_kind = if of_kind.is_empty() { fits.iter().collect() } else { of_kind };
        of_kind.get((roll.clamp(0.0, 0.999_99) * of_kind.len() as f32) as usize).map(|w| (**w).clone())
    }

    fn word_width(&self, word: &Word) -> f32 {
        let n = word.shown.chars().count() as f32;
        match self.kind {
            Kind::Typing => n * LETTER_WIDTH,
            Kind::Hanzi => (n * HANZI_WIDTH).max(word.pinyin.as_ref().map_or(0.0, |p| p.chars().count() as f32 * 8.0 * SCALE)),
        }
    }

    fn spawn(&mut self, mut roll: impl FnMut() -> f32) {
        let Some(word) = self.pick(roll()) else {
            return;
        };
        let at = spawn_point(self.size, self.word_width(&word), &mut roll);
        let pos = at - self.size / 2.0;
        let speed = pos.length() / difficulty::SURVIVOR_APPROACH_SECONDS[self.difficulty.index()];
        // Rule 14: the next one after the time to type this one at the rate.
        let letters = word.answer.chars().count() as f64;
        self.next_spawn = (60.0 * (letters + 1.0) / 5.0 / self.rate()) as f32;
        self.next_id += 1;
        self.foes.push(Foe { id: self.next_id, word, pos, from: pos.length(), speed, targeted: false, entity: None });
    }

    /// Rules 7 to 9: the word typed, Enter pressed.
    fn fire(&mut self) {
        let typed = answer_of(&self.input);
        self.input.clear();
        let target = self.foes.iter().filter(|f| !f.targeted && f.word.answer == typed && !typed.is_empty()).min_by(|a, b| a.pos.length().total_cmp(&b.pos.length()));
        let Some(foe) = target else {
            self.wrong = 1.0;
            return;
        };
        let (id, pos) = (foe.id, foe.pos);
        self.aim = pos.y.atan2(pos.x);
        for delay in [0.0, SECOND_SHOT] {
            self.shots.push(Shot { pos: Vec2::ZERO, target: id, aim: pos, delay, entity: None });
        }
        if let Some(foe) = self.foes.iter_mut().find(|f| f.id == id) {
            foe.targeted = true;
        }
    }

    /// One step of `dt` seconds of play. The foes and the shots gone are returned, to despawn.
    fn step(&mut self, dt: f32, roll: impl FnMut() -> f32) -> Vec<Entity> {
        let mut gone = Vec::new();
        if self.state != State::Playing {
            return gone;
        }
        self.elapsed += dt;
        self.since_hit += dt;
        self.hurt = (self.hurt - 2.5 * dt).max(0.0);
        self.wrong = (self.wrong - 3.0 * dt).max(0.0);
        if self.since_hit >= SHIELD_DELAY {
            self.shield = (self.shield + difficulty::SURVIVOR_SHIELD_PER_SECOND[self.difficulty.index()] * dt).min(FULL);
        }
        self.next_spawn -= dt;
        if self.next_spawn <= 0.0 && self.size.x > 0.0 {
            self.spawn(roll);
        }
        // Rule 11: the words walk to the player and hurt.
        let mut damage = 0.0;
        self.foes.retain_mut(|foe| {
            if !foe.targeted {
                let step = foe.speed * dt;
                let to = -foe.pos;
                foe.pos += to.normalize_or_zero() * step.min(to.length());
            }
            let hit = foe.pos.length() <= PLAYER_RADIUS && !foe.targeted;
            if hit {
                damage += DAMAGE;
                gone.extend(foe.entity);
            }
            !hit
        });
        if damage > 0.0 {
            let absorbed = damage.min(self.shield);
            self.shield -= absorbed;
            self.health = (self.health - (damage - absorbed)).max(0.0);
            self.since_hit = 0.0;
            self.hurt = 1.0;
        }
        // The shots fly to their words, the first one there destroys it.
        let mut destroyed = Vec::new();
        for shot in &mut self.shots {
            shot.delay -= dt;
            if shot.delay > 0.0 {
                continue;
            }
            if let Some(foe) = self.foes.iter().find(|f| f.id == shot.target) {
                shot.aim = foe.pos;
            }
            let to = shot.aim - shot.pos;
            let step = SHOT_SPEED * dt;
            if to.length() <= step {
                shot.pos = shot.aim;
                // The first shot there destroys the word, the second finds it gone.
                if self.foes.iter().any(|f| f.id == shot.target) && !destroyed.contains(&shot.target) {
                    destroyed.push(shot.target);
                }
            } else {
                shot.pos += to.normalize() * step;
            }
        }
        self.shots.retain(|shot| {
            let arrived = shot.delay <= 0.0 && shot.pos == shot.aim;
            if arrived {
                gone.extend(shot.entity);
            }
            !arrived
        });
        let mut shot_down = Vec::new();
        self.foes.retain(|foe| {
            let dead = destroyed.contains(&foe.id);
            if dead {
                shot_down.push(foe.word.clone());
                gone.extend(foe.entity);
            }
            !dead
        });
        self.words += destroyed.len() as u32;
        // Rule 12: a word shot down gives shield by its letters, the long words more.
        let per_letter = difficulty::SURVIVOR_SHIELD_PER_LETTER[self.difficulty.index()];
        for word in &shot_down {
            self.shield = (self.shield + per_letter * word.answer.chars().count() as f32).min(FULL);
        }
        if self.health <= 0.0 {
            self.state = State::Over;
            self.over_for = 0.0;
        }
        gone
    }

    /// The entities of the foes and the shots, to despawn when the game ends.
    fn entities(&mut self) -> Vec<Entity> {
        let all = self.foes.iter().filter_map(|f| f.entity).chain(self.shots.iter().filter_map(|s| s.entity)).collect();
        self.foes.clear();
        self.shots.clear();
        all
    }
}

/// The words of the marine: the most common English words (level 10 of SCOWL), letters only.
/// The common English words (SCOWL up to level 10) typed with `known` letters only: the ones
/// with a `fresh` letter are fresh.
fn english_words(known: &[char], fresh: &[char]) -> Vec<Word> {
    let mut words = Vec::new();
    let mut level = 0;
    for line in crate::language::Language::English.texts().dictionary.lines() {
        if let Some(l) = line.strip_prefix("= ") {
            level = l.trim().parse().unwrap_or(99);
            continue;
        }
        if line.starts_with('#') || level > 10 {
            continue;
        }
        let word = line.trim();
        let typed = |c: char| known.contains(&c) || fresh.contains(&c);
        if (2..=12).contains(&word.len()) && word.chars().all(|c| c.is_ascii_lowercase() && typed(c)) {
            let is_fresh = word.chars().any(|c| fresh.contains(&c));
            words.push(Word { shown: word.to_string(), answer: word.to_string(), pinyin: None, fresh: is_fresh });
        }
    }
    words
}

/// Rule 20, the marine: the words of the letters of the basic lessons passed, the ones with a
/// letter of the last lesson passed fresh. Too few words (the first lessons): the lessons ahead
/// fill the pool up to [`difficulty::SURVIVOR_MIN_POOL`].
fn typing_pool(progress: &Progress, grid: &crate::klavaro::KbdGrid) -> Vec<Word> {
    use crate::klavaro::basic::lesson_char_set;
    let sessions = progress.layouts.get(progress.layout.key()).map(|l| l.sessions.as_slice()).unwrap_or_default();
    let passed = |lesson: usize| {
        crate::lessons::best_grade(sessions.iter().filter(|s| s.lesson == Some(lesson)), crate::progress::ExerciseMode::Basic).is_some()
    };
    let mut lessons: Vec<usize> = (1..=crate::klavaro::N_BASIC_LESSONS).filter(|l| passed(*l)).collect();
    let mut ahead = (1..=crate::klavaro::N_BASIC_LESSONS).filter(|l| !passed(*l));
    loop {
        let (last, earlier) = match lessons.split_last() {
            Some((last, earlier)) => (vec![*last], earlier.to_vec()),
            None => (Vec::new(), Vec::new()),
        };
        let chars_of = |ls: &[usize]| -> Vec<char> { ls.iter().flat_map(|l| lesson_char_set(*l, grid)).collect() };
        let (known, fresh) = (chars_of(&earlier), chars_of(&last));
        let fresh: Vec<char> = fresh.into_iter().filter(|c| !known.contains(c)).collect();
        let words = english_words(&known, &fresh);
        if words.len() >= difficulty::SURVIVOR_MIN_POOL {
            return words;
        }
        match ahead.next() {
            Some(next) => lessons.push(next),
            None => return words,
        }
    }
}

/// Rule 20, the ink warrior: the words learned (the levels done and the words done of the
/// current level), the last [`FRESH_HANZI`] learned fresh. Too few: the current level fills
/// the pool up to [`difficulty::SURVIVOR_MIN_POOL`].
fn hanzi_pool(progress: &Progress, data: &crate::hanzi::data::HanziData, with_pinyin: bool) -> Vec<Word> {
    let hanzi = &progress.hanzi;
    let word_of = |i: usize, fresh: bool| {
        data.words.get(i).map(|w| Word { shown: w.word.clone(), answer: answer_of(&w.pinyin), pinyin: with_pinyin.then(|| w.pinyin.clone()), fresh })
    };
    // In the order they were learned: the levels done, then the current level up to its word.
    let mut learned: Vec<usize> = Vec::new();
    for (i, level) in data.levels.iter().enumerate() {
        if hanzi.levels_done.contains_key(&i) {
            learned.extend(level.words.clone());
        } else if i == hanzi.level {
            learned.extend(level.words.clone().take(hanzi.word));
        }
    }
    let fresh_from = learned.len().saturating_sub(FRESH_HANZI);
    let mut words: Vec<Word> = learned.iter().enumerate().filter_map(|(n, i)| word_of(*i, n >= fresh_from)).collect();
    if words.len() < difficulty::SURVIVOR_MIN_POOL
        && let Some(level) = data.levels.get(hanzi.level)
    {
        words.extend(level.words.clone().filter(|i| !learned.contains(i)).filter_map(|i| word_of(i, true)));
    }
    words.retain(|w| !w.answer.is_empty());
    words.dedup_by(|a, b| a.shown == b.shown);
    words
}

/// The hanzi words learned last that are fresh.
const FRESH_HANZI: usize = 3;

/// Starts a game, from the main menu.
#[derive(Message, Debug, Clone, Copy)]
pub struct StartSurvivor(pub Kind);

#[derive(Component)]
struct SurvivorRoot;
#[derive(Component)]
struct Arena;
#[derive(Component)]
struct Hero;
#[derive(Component)]
struct RateText;
#[derive(Component)]
struct TimeText;
#[derive(Component)]
struct HealthFill;
#[derive(Component)]
struct ShieldFill;
#[derive(Component)]
struct InputBox;
/// The names of the bars.
#[derive(Component)]
struct BarLabel;
/// The ring around the player at the distance a word hurts.
#[derive(Component)]
struct Ring;
#[derive(Component)]
struct InputText;
/// The blinking prompt of the input box.
#[derive(Component)]
struct Caret;
/// The Enter key at the right of the input box, green when Enter would hit a word.
#[derive(Component)]
struct EnterCap;
#[derive(Component)]
struct Card;
#[derive(Component)]
struct CardTitle;
#[derive(Component)]
struct CardBody;
#[derive(Component)]
struct CardStar(usize);
#[derive(Component)]
struct CardButton;
#[derive(Component)]
struct CardButtonText(usize);
#[derive(Component)]
struct FoeHead;
#[derive(Component)]
struct FoeTail;
#[derive(Component)]
struct FoePinyin;

/// The images of the heroes, drawn once: white and gray, the image node tints the ink warrior.
#[derive(Resource, Default)]
pub struct Heroes {
    pub marine: Handle<Image>,
    pub warrior: Handle<Image>,
}

pub struct SurvivorPlugin;

impl Plugin for SurvivorPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>()
            .init_resource::<Heroes>()
            .add_message::<StartSurvivor>()
            .add_systems(Startup, (draw_heroes, spawn_view).chain())
            .add_systems(Update, (start, leave, read_keys, play, show, show_hud, show_card).chain().after(crate::game::GameSystems))
            .add_systems(Update, harness_start.before(start));
    }
}

const HERO_SIZE: u32 = 192;

fn image_of(pixmap: Pixmap) -> Image {
    Image::new(
        Extent3d { width: pixmap.width(), height: pixmap.height(), depth_or_array_layers: 1 },
        TextureDimension::D2,
        pixmap.data().to_vec(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
    )
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Paint<'static> {
    let mut paint = Paint::default();
    paint.set_color_rgba8(r, g, b, a);
    paint.anti_alias = true;
    paint
}

/// The marine seen from above, facing right: the pack, the armored shoulders, the rifle held
/// in both hands, the helmet with its visor.
pub fn marine() -> Pixmap {
    let mut p = Pixmap::new(HERO_SIZE, HERO_SIZE).expect("the marine");
    let s = HERO_SIZE as f32 / 128.0;
    let t = Transform::from_scale(s, s);
    let fill = |p: &mut Pixmap, pb: PathBuilder, paint: &Paint| {
        if let Some(path) = pb.finish() {
            p.fill_path(&path, paint, FillRule::Winding, t, None);
        }
    };
    // The shadow.
    let mut pb = PathBuilder::new();
    pb.push_oval(SkRect::from_xywh(26.0, 30.0, 76.0, 72.0).expect("oval"));
    fill(&mut p, pb, &rgba(0, 0, 0, 60));
    // The pack.
    let mut pb = PathBuilder::new();
    pb.push_rect(SkRect::from_xywh(30.0, 46.0, 16.0, 36.0).expect("rect"));
    fill(&mut p, pb, &rgba(58, 66, 52, 255));
    // The shoulders, wide plates.
    let mut pb = PathBuilder::new();
    pb.push_oval(SkRect::from_xywh(38.0, 30.0, 40.0, 68.0).expect("oval"));
    fill(&mut p, pb, &rgba(78, 98, 64, 255));
    for y in [30.0, 76.0] {
        let mut pb = PathBuilder::new();
        pb.push_oval(SkRect::from_xywh(42.0, y, 30.0, 22.0).expect("oval"));
        fill(&mut p, pb, &rgba(104, 128, 84, 255));
    }
    // The rifle, from the chest to the right, and the hands on it.
    let mut pb = PathBuilder::new();
    pb.push_rect(SkRect::from_xywh(60.0, 66.0, 60.0, 8.0).expect("rect"));
    fill(&mut p, pb, &rgba(40, 42, 46, 255));
    let mut pb = PathBuilder::new();
    pb.push_rect(SkRect::from_xywh(112.0, 67.0, 12.0, 6.0).expect("rect"));
    fill(&mut p, pb, &rgba(20, 20, 22, 255));
    for (x, y) in [(76.0, 70.0), (98.0, 70.0)] {
        let mut pb = PathBuilder::new();
        pb.push_circle(x, y, 6.0);
        fill(&mut p, pb, &rgba(70, 84, 58, 255));
    }
    // The helmet and its visor, looking right.
    let mut pb = PathBuilder::new();
    pb.push_circle(60.0, 64.0, 19.0);
    fill(&mut p, pb, &rgba(92, 114, 74, 255));
    let mut pb = PathBuilder::new();
    pb.push_circle(56.0, 58.0, 7.0);
    fill(&mut p, pb, &rgba(140, 164, 118, 255));
    let mut pb = PathBuilder::new();
    pb.move_to(72.0, 54.0);
    pb.quad_to(82.0, 64.0, 72.0, 74.0);
    let visor = Stroke { width: 5.0, line_cap: LineCap::Round, ..Default::default() };
    if let Some(path) = pb.finish() {
        p.stroke_path(&path, &rgba(0, 229, 255, 255), &visor, t, None);
    }
    p
}

/// The ink warrior seen from above, facing right, in brush strokes of one ink: the robe, the
/// sleeves, the staff held out, the head with its knot. White, the image node gives the ink.
pub fn warrior() -> Pixmap {
    let mut p = Pixmap::new(HERO_SIZE, HERO_SIZE).expect("the warrior");
    let s = HERO_SIZE as f32 / 128.0;
    let t = Transform::from_scale(s, s);
    let ink = |a: u8| rgba(255, 255, 255, a);
    let brush = |p: &mut Pixmap, pb: PathBuilder, width: f32, a: u8| {
        if let Some(path) = pb.finish() {
            let stroke = Stroke { width, line_cap: LineCap::Round, ..Default::default() };
            p.stroke_path(&path, &ink(a), &stroke, t, None);
        }
    };
    // The robe, a wide wash, then its outline.
    let mut pb = PathBuilder::new();
    pb.push_oval(SkRect::from_xywh(36.0, 34.0, 44.0, 60.0).expect("oval"));
    if let Some(path) = pb.finish() {
        p.fill_path(&path, &ink(70), FillRule::Winding, t, None);
    }
    let mut pb = PathBuilder::new();
    pb.move_to(48.0, 34.0);
    pb.cubic_to(28.0, 44.0, 28.0, 84.0, 48.0, 94.0);
    brush(&mut p, pb, 6.0, 230);
    // The sleeves reaching to the staff.
    let mut pb = PathBuilder::new();
    pb.move_to(58.0, 40.0);
    pb.quad_to(80.0, 44.0, 92.0, 60.0);
    brush(&mut p, pb, 7.0, 220);
    let mut pb = PathBuilder::new();
    pb.move_to(58.0, 88.0);
    pb.quad_to(78.0, 84.0, 84.0, 68.0);
    brush(&mut p, pb, 7.0, 220);
    // The staff, held out, thinning at its tip.
    let mut pb = PathBuilder::new();
    pb.move_to(70.0, 72.0);
    pb.line_to(124.0, 56.0);
    brush(&mut p, pb, 4.0, 255);
    let mut pb = PathBuilder::new();
    pb.move_to(70.0, 72.0);
    pb.line_to(40.0, 81.0);
    brush(&mut p, pb, 3.0, 200);
    // The head and its knot.
    let mut pb = PathBuilder::new();
    pb.push_circle(60.0, 64.0, 13.0);
    if let Some(path) = pb.finish() {
        p.fill_path(&path, &ink(255), FillRule::Winding, t, None);
    }
    let mut pb = PathBuilder::new();
    pb.push_circle(50.0, 64.0, 5.5);
    if let Some(path) = pb.finish() {
        p.fill_path(&path, &ink(255), FillRule::Winding, t, None);
    }
    p
}

fn draw_heroes(mut heroes: ResMut<Heroes>, mut images: ResMut<Assets<Image>>) {
    heroes.marine = images.add(image_of(marine()));
    heroes.warrior = images.add(image_of(warrior()));
}

/// Centered on its place: half its size back.
fn centered() -> UiTransform {
    UiTransform { translation: Val2::new(percent(-50), percent(-50)), ..default() }
}

fn spawn_view(mut commands: Commands, heroes: Res<Heroes>, asset_server: Res<AssetServer>) {
    let font = |bold: bool, size: f32| TextFont {
        font: bevy::text::FontSource::Handle(asset_server.load(if bold {
            bevy::feathers::constants::fonts::BOLD
        } else {
            bevy::feathers::constants::fonts::REGULAR
        })),
        font_size: FontSize::Px(size),
        ..default()
    };
    let root = commands
        .spawn((
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), display: Display::None, overflow: Overflow::clip(), ..default() },
            BackgroundColor(Color::NONE),
            GlobalZIndex(55),
            SurvivorRoot,
        ))
        .id();
    commands.spawn((Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100), ..default() }, Pickable::IGNORE, Arena, ChildOf(root)));
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            top: percent(50),
            width: px(2.0 * PLAYER_RADIUS),
            height: px(2.0 * PLAYER_RADIUS),
            border: UiRect::all(px(2)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        centered(),
        BackgroundColor(Color::NONE),
        BorderColor::all(Color::NONE),
        Pickable::IGNORE,
        Ring,
        ChildOf(root),
    ));
    commands.spawn((
        Node { position_type: PositionType::Absolute, left: percent(50), top: percent(50), width: px(HERO_PX), height: px(HERO_PX), ..default() },
        UiTransform { translation: Val2::new(percent(-50), percent(-50)), ..default() },
        ImageNode { image: heroes.marine.clone(), ..default() },
        Pickable::IGNORE,
        Hero,
        ChildOf(root),
    ));
    // Rule 2: the rate and the time, at the top in the middle.
    let rate = commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: px(14), left: percent(50), flex_direction: FlexDirection::Column, align_items: AlignItems::Center, ..default() },
            UiTransform { translation: Val2::new(percent(-50), px(0)), ..default() },
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    commands.spawn((Text::new(""), font(true, 30.0), TextColor::WHITE, RateText, Pickable::IGNORE, ChildOf(rate)));
    commands.spawn((Text::new(""), font(false, 16.0), TextColor::WHITE, TimeText, Pickable::IGNORE, ChildOf(rate)));
    // Rule 3: the bars at the top right.
    let bars = commands
        .spawn((
            Node { position_type: PositionType::Absolute, top: px(16), right: px(16), width: px(240), flex_direction: FlexDirection::Column, row_gap: px(6), ..default() },
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    for (name, shield) in [("Health", false), ("Shield", true)] {
        commands.spawn((Text::new(name), font(false, 14.0), TextColor::WHITE, BarLabel, Pickable::IGNORE, ChildOf(bars)));
        let track = commands
            .spawn((
                Node { width: percent(100), height: px(14), border_radius: BorderRadius::all(px(7)), overflow: Overflow::clip(), ..default() },
                BackgroundColor(Color::NONE),
                Pickable::IGNORE,
                ChildOf(bars),
            ))
            .id();
        let fill = commands.spawn((Node { width: percent(100), height: percent(100), border_radius: BorderRadius::all(px(7)), ..default() }, BackgroundColor(Color::WHITE), Pickable::IGNORE, ChildOf(track))).id();
        if shield {
            commands.entity(fill).insert(ShieldFill);
        } else {
            commands.entity(fill).insert(HealthFill);
        }
    }
    // Rule 4: the input box at the bottom in the middle.
    let input = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: px(28),
                left: percent(50),
                width: px(380),
                height: px(54),
                padding: UiRect::axes(px(16), px(0)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                column_gap: px(2),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(10)),
                ..default()
            },
            UiTransform { translation: Val2::new(percent(-50), px(0)), ..default() },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::WHITE),
            Pickable::IGNORE,
            InputBox,
            ChildOf(root),
        ))
        .id();
    commands.spawn((Text::new(""), font(false, 26.0), TextColor::WHITE, InputText, Pickable::IGNORE, ChildOf(input)));
    // The prompt, blinking after the letters; the Enter key is added by `start`, in the colors
    // of the keyboard.
    commands.spawn((Node { width: px(2), height: px(28), ..default() }, BackgroundColor(Color::WHITE), Caret, Pickable::IGNORE, ChildOf(input)));
    // The card of the pause and of the game over.
    let card = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                top: percent(50),
                display: Display::None,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(12),
                padding: UiRect::axes(px(36), px(24)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(14)),
                ..default()
            },
            centered(),
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::WHITE),
            GlobalZIndex(56),
            Card,
            ChildOf(root),
        ))
        .id();
    commands.spawn((Text::new(""), font(true, 30.0), TextColor::WHITE, CardTitle, ChildOf(card)));
    let stars = commands.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(4), ..default() }, ChildOf(card))).id();
    for i in 0..3 {
        commands.spawn((
            Node { width: px(32), height: px(32), ..default() },
            ImageNode::default(),
            crate::icons::IconNode(crate::icons::Icon::StarEmpty),
            CardStar(i),
            ChildOf(stars),
        ));
    }
    commands.spawn((Text::new(""), font(false, 17.0), TextColor::WHITE, TextLayout { justify: Justify::Center, ..default() }, CardBody, ChildOf(card)));
    let buttons = commands.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(12), margin: UiRect::top(px(6)), ..default() }, ChildOf(card))).id();
    for i in 0..2 {
        let button = commands
            .spawn((
                Node { padding: UiRect::axes(px(18), px(8)), border_radius: BorderRadius::all(px(8)), ..default() },
                BackgroundColor(Color::NONE),
                CardButton,
                ChildOf(buttons),
            ))
            .id();
        commands.spawn((Text::new(""), font(false, 17.0), TextColor::WHITE, Pickable::IGNORE, CardButtonText(i), ChildOf(button)));
        commands.entity(button).observe(move |_: On<PointerClick>, mut game: ResMut<Game>, mut panel: ResMut<Panel>, mut starts: MessageWriter<StartSurvivor>| {
            card_action(i, &mut game, &mut panel, &mut starts);
        });
    }
}

/// A button of the card, or its key: the first one resumes (paused) or plays again (over),
/// the second one goes back to the main menu.
fn card_action(button: usize, game: &mut Game, panel: &mut Panel, starts: &mut MessageWriter<StartSurvivor>) {
    match (button, game.state) {
        (0, State::Paused) => game.state = State::Playing,
        (0, State::Over) => {
            starts.write(StartSurvivor(game.kind));
        }
        (1, _) => *panel = Panel::Home,
        _ => {}
    }
}

/// For the screenshot harness: `CLAUDRALINGO_SURVIVOR=typing` (or `hanzi`) starts a game at
/// the 50th frame, after the harness has closed the main menu.
fn harness_start(mut frame: Local<u32>, mut starts: MessageWriter<StartSurvivor>) {
    *frame += 1;
    if *frame != 50 {
        return;
    }
    match std::env::var("CLAUDRALINGO_SURVIVOR").as_deref() {
        Ok("typing") => {
            starts.write(StartSurvivor(Kind::Typing));
        }
        Ok("hanzi") => {
            starts.write(StartSurvivor(Kind::Hanzi));
        }
        _ => {}
    }
}

/// A game starts: the words of its kind, the panel.
#[allow(clippy::too_many_arguments)]
fn start(
    mut starts: MessageReader<StartSurvivor>,
    mut game: ResMut<Game>,
    mut panel: ResMut<Panel>,
    progress: Res<Progress>,
    hanzi: Res<crate::hanzi::data::HanziData>,
    layout: Res<crate::game::ActiveLayout>,
    grid: Res<crate::game::Grid>,
    theme: Res<UiTheme>,
    asset_server: Res<AssetServer>,
    boxes: Query<Entity, With<InputBox>>,
    caps: Query<Entity, With<EnterCap>>,
    mut commands: Commands,
) {
    let Some(StartSurvivor(kind)) = starts.read().last().copied() else {
        return;
    };
    // The Enter key, as in the lessons: in the layout and the theme of now.
    for cap in &caps {
        commands.entity(cap).try_despawn();
    }
    if let Ok(input) = boxes.single() {
        let cap = crate::ui::spawn_keycap(&mut commands, input, crate::klavaro::UPSYM, &layout.0, &theme, &asset_server, 1.2);
        commands.entity(cap).insert((EnterCap, Node {
            position_type: PositionType::Absolute,
            right: px(10),
            min_width: px(24.0 * 1.2),
            height: px(26.0 * 1.2),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            padding: UiRect { left: px(6.0), right: px(6.0), top: px(0), bottom: px(2.4) },
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(4.8)),
            ..default()
        }));
    }
    for entity in game.entities() {
        commands.entity(entity).try_despawn();
    }
    let difficulty = progress.difficulty;
    let pool = match kind {
        Kind::Typing => typing_pool(&progress, &grid.0),
        Kind::Hanzi => hanzi_pool(&progress, &hanzi, difficulty::SURVIVOR_PINYIN_REVEAL[difficulty.index()].is_some()),
    };
    let best_before = best(&progress, kind).map(|r| r.seconds);
    game.start(kind, difficulty, pool, best_before);
    *panel = Panel::Survivor;
}

/// Rule 13: the main menu (or any other panel) ends a game, not recorded.
fn leave(panel: Res<Panel>, mut game: ResMut<Game>, mut commands: Commands) {
    if *panel != Panel::Survivor && game.state != State::Off {
        for entity in game.entities() {
            commands.entity(entity).try_despawn();
        }
        game.state = State::Off;
    }
}

/// The keyboard, while the game is open: the letters, Backspace, Enter fires, Escape pauses,
/// Escape twice leaves.
fn read_keys(
    mut events: MessageReader<KeyboardInput>,
    mut game: ResMut<Game>,
    mut panel_mut: ResMut<Panel>,
    mut starts: MessageWriter<StartSurvivor>,
    time: Res<Time<Real>>,
    mut second: ResMut<crate::home::SecondEscape>,
) {
    if *panel_mut != Panel::Survivor {
        events.clear();
        return;
    }
    for event in events.read() {
        if event.state != ButtonState::Pressed {
            continue;
        }
        // Esc twice within a moment leaves for the main menu, as everywhere (rule 13); the first
        // one still pauses or resumes.
        if event.logical_key == Key::Escape && !event.repeat && game.state != State::Over && second.pressed(time.elapsed_secs_f64(), "leave the game") {
            *panel_mut = Panel::Home;
            continue;
        }
        match (game.state, &event.logical_key) {
            (State::Playing, Key::Escape) => game.state = State::Paused,
            (State::Paused, Key::Escape) => game.state = State::Playing,
            (State::Over, Key::Escape) => card_action(1, &mut game, &mut panel_mut, &mut starts),
            (State::Over, Key::Enter) if game.over_for >= OVER_GRACE => card_action(0, &mut game, &mut panel_mut, &mut starts),
            (State::Paused, Key::Enter) => game.state = State::Playing,
            (State::Playing, Key::Enter) => game.fire(),
            (State::Playing, Key::Backspace) => {
                game.input.pop();
            }
            (State::Playing, _) if !event.repeat => {
                let letters = event.text.as_deref().unwrap_or_default().chars().filter(|c| c.is_alphabetic() || *c == '\'');
                for c in letters.flat_map(char::to_lowercase) {
                    if game.input.chars().count() < 24 {
                        game.input.push(c);
                    }
                }
            }
            _ => {}
        }
    }
}

/// The game goes on, and its game over is recorded.
fn play(
    time: Res<Time>,
    mut game: ResMut<Game>,
    mut progress: ResMut<Progress>,
    roots: Query<&ComputedNode, With<SurvivorRoot>>,
    mut commands: Commands,
) {
    if let Ok(node) = roots.single() {
        let size = node.size() * node.inverse_scale_factor;
        if size.x > 0.0 {
            game.size = size;
        }
    }
    let dt = time.delta_secs().min(0.1);
    if game.state == State::Over {
        game.over_for += dt;
        return;
    }
    let was = game.state;
    for entity in game.step(dt, fastrand::f32) {
        commands.entity(entity).try_despawn();
    }
    if was == State::Playing && game.state == State::Over {
        let record = Record {
            kind: game.kind,
            seconds: game.elapsed as f64,
            words: game.words,
            difficulty: game.difficulty,
            finished_at: crate::progress::now_unix_seconds(),
        };
        keep(&mut progress.survivor, record);
        progress.save();
    }
}

/// The colors of the game, from the theme.
struct Palette {
    main: Color,
    dim: Color,
    green: Color,
    red: Color,
    key_bg: Color,
    border: Color,
    accent: Color,
    window: Color,
}

impl Palette {
    fn of(theme: &UiTheme) -> Self {
        Palette {
            main: theme.color(&feathers_tokens::TEXT_MAIN),
            dim: theme.color(&feathers_tokens::TEXT_DIM),
            green: theme.color(&tokens::CHAR_CORRECT),
            red: theme.color(&tokens::CHAR_WRONG),
            key_bg: theme.color(&tokens::KEY_BG),
            border: theme.color(&tokens::KEY_BORDER),
            accent: theme.color(&tokens::CURSOR),
            window: theme.color(&feathers_tokens::WINDOW_BG),
        }
    }
}

fn set_text(text: &mut Text, value: &str) {
    if text.0 != value {
        text.0 = value.to_string();
    }
}

/// The screen follows the game: the words, the shots, the player, the bars, the box, the card.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show(
    mut game: ResMut<Game>,
    panel: Res<Panel>,
    theme: Res<UiTheme>,
    heroes: Res<Heroes>,
    asset_server: Res<AssetServer>,
    hanzi_font: Res<crate::hanzi::HanziFont>,
    mut roots: Query<(&mut Node, &mut BackgroundColor), With<SurvivorRoot>>,
    arenas: Query<Entity, With<Arena>>,
    mut places: Query<(&mut Node, &mut BorderColor), (Without<SurvivorRoot>, Without<Card>, Without<InputBox>, Without<HealthFill>, Without<ShieldFill>)>,
    mut spans: Query<(&mut TextSpan, &mut TextColor, Has<FoeHead>)>,
    mut pinyins: Query<&mut Visibility, With<FoePinyin>>,
    children: Query<&Children>,
    mut hero: Query<(&mut ImageNode, &mut UiTransform), With<Hero>>,
    mut commands: Commands,
) {
    let open = *panel == Panel::Survivor && game.state != State::Off;
    let palette = Palette::of(&theme);
    for (mut node, mut background) in &mut roots {
        let display = if open { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        background.0 = palette.window;
    }
    let Ok(arena) = arenas.single() else {
        return;
    };
    if !open {
        return;
    }
    let game = &mut *game;
    let center = game.size / 2.0;
    let typed = answer_of(&game.input);
    let mono = bevy::text::FontSource::Handle(asset_server.load(bevy::feathers::constants::fonts::MONO));
    let kind = game.kind;
    // The words: spawned once, placed every frame.
    for foe in &mut game.foes {
        let at = center + foe.pos;
        let entity = *foe.entity.get_or_insert_with(|| spawn_foe(&mut commands, arena, kind, &foe.word, &palette, &mono, &hanzi_font.0));
        // Rule 10: the letters typed, in green on the words they start.
        let started = !typed.is_empty() && foe.word.answer.starts_with(&typed) && !foe.targeted;
        if let Ok((mut node, mut border)) = places.get_mut(entity) {
            node.left = px(at.x);
            node.top = px(at.y);
            let wanted = BorderColor::all(if started {
                palette.green
            } else if foe.targeted {
                palette.accent
            } else {
                palette.border
            });
            if *border != wanted {
                *border = wanted;
            }
        }
        if kind == Kind::Hanzi && foe.word.pinyin.is_some() {
            let wanted = if foe.pinyin_shown(game.difficulty) { Visibility::Inherited } else { Visibility::Hidden };
            for child in children.iter_descendants(entity) {
                if let Ok(mut visibility) = pinyins.get_mut(child)
                    && *visibility != wanted
                {
                    *visibility = wanted;
                }
            }
        }
        if kind == Kind::Typing {
            let head = if started { typed.len().min(foe.word.shown.len()) } else { 0 };
            for child in children.iter_descendants(entity) {
                if let Ok((mut span, mut color, is_head)) = spans.get_mut(child) {
                    let text = if is_head { &foe.word.shown[..head] } else { &foe.word.shown[head..] };
                    if span.0 != text {
                        span.0 = text.to_string();
                    }
                    color.0 = if is_head { palette.green } else { palette.main };
                }
            }
        }
    }
    // The shots: gold tracers of the rifle, drops of ink of the staff.
    let shot_color = match kind {
        Kind::Typing => theme.color(&tokens::GRADE_GREAT),
        Kind::Hanzi => palette.main,
    };
    for shot in &mut game.shots {
        let at = center + shot.pos;
        let entity = *shot.entity.get_or_insert_with(|| {
            commands
                .spawn((
                    Node { position_type: PositionType::Absolute, width: px(10), height: px(10), border_radius: BorderRadius::MAX, display: Display::None, ..default() },
                    centered(),
                    BackgroundColor(shot_color),
                    BorderColor::all(Color::NONE),
                    Pickable::IGNORE,
                    ChildOf(arena),
                ))
                .id()
        });
        if let Ok((mut node, _)) = places.get_mut(entity) {
            node.left = px(at.x);
            node.top = px(at.y);
            let display = if shot.delay <= 0.0 { Display::Flex } else { Display::None };
            if node.display != display {
                node.display = display;
            }
        }
    }
    // The player: turned to its last word, red when hit.
    for (mut image, mut transform) in &mut hero {
        let wanted = match kind {
            Kind::Typing => heroes.marine.clone(),
            Kind::Hanzi => heroes.warrior.clone(),
        };
        if image.image != wanted {
            image.image = wanted;
        }
        let base = if kind == Kind::Hanzi { palette.main } else { Color::WHITE };
        image.color = base.mix(&palette.red, game.hurt);
        transform.rotation = Rot2::radians(game.aim);
    }
}

/// A word on the screen: a tag, its letters in two parts (typed, to type), or its hanzi.
fn spawn_foe(commands: &mut Commands, arena: Entity, kind: Kind, word: &Word, palette: &Palette, mono: &bevy::text::FontSource, hanzi: &Handle<Font>) -> Entity {
    let tag = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                padding: UiRect::axes(px(10.0 * SCALE), px(4.0 * SCALE)),
                border: UiRect::all(px(2)),
                border_radius: BorderRadius::all(px(8.0 * SCALE)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            centered(),
            BackgroundColor(palette.key_bg.with_alpha(0.92)),
            BorderColor::all(palette.border),
            Pickable::IGNORE,
            ChildOf(arena),
        ))
        .id();
    match kind {
        Kind::Typing => {
            commands.spawn((
                Text::new(""),
                TextFont { font: mono.clone(), font_size: FontSize::Px(22.0 * SCALE), ..default() },
                TextColor(palette.main),
                Pickable::IGNORE,
                ChildOf(tag),
                children![(TextSpan::new(""), TextColor(palette.green), FoeHead), (TextSpan::new(word.shown.clone()), TextColor(palette.main), FoeTail)],
            ));
        }
        Kind::Hanzi => {
            commands.spawn((
                Text::new(word.shown.clone()),
                TextFont { font: bevy::text::FontSource::Handle(hanzi.clone()), font_size: FontSize::Px(30.0 * SCALE), ..default() },
                TextColor(palette.main),
                Pickable::IGNORE,
                ChildOf(tag),
            ));
            if let Some(pinyin) = &word.pinyin {
                commands.spawn((
                    Text::new(pinyin.clone()),
                    TextFont { font: mono.clone(), font_size: FontSize::Px(13.0 * SCALE), ..default() },
                    TextColor(palette.dim),
                    // Shown by `show` when the word comes close enough, its place kept.
                    Visibility::Hidden,
                    FoePinyin,
                    Pickable::IGNORE,
                    ChildOf(tag),
                ));
            }
        }
    }
    tag
}

/// The rate and the time, the bars, the input box.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_hud(
    game: Res<Game>,
    panel: Res<Panel>,
    theme: Res<UiTheme>,
    mut rates: Query<(&mut Text, &mut TextColor), (With<RateText>, Without<TimeText>, Without<InputText>)>,
    mut times: Query<(&mut Text, &mut TextColor), (With<TimeText>, Without<InputText>)>,
    mut inputs: Query<(&mut Text, &mut TextColor), (With<InputText>, Without<BarLabel>)>,
    mut labels: Query<&mut TextColor, (With<BarLabel>, Without<RateText>, Without<TimeText>, Without<InputText>)>,
    mut rings: Query<(&mut BorderColor, &mut BackgroundColor), (With<Ring>, Without<InputBox>, Without<HealthFill>, Without<ShieldFill>)>,
    mut fills: Query<(&mut Node, &mut BackgroundColor, Option<&ChildOf>, Has<HealthFill>), Or<(With<HealthFill>, With<ShieldFill>)>>,
    mut tracks: Query<&mut BackgroundColor, (Without<HealthFill>, Without<ShieldFill>, Without<InputBox>, Without<Ring>, Without<Caret>, Without<EnterCap>)>,
    mut boxes: Query<(&mut BorderColor, &mut BackgroundColor), (With<InputBox>, Without<HealthFill>, Without<ShieldFill>)>,
    mut carets: Query<(&mut Visibility, &mut BackgroundColor), (With<Caret>, Without<InputBox>, Without<HealthFill>, Without<ShieldFill>, Without<Ring>)>,
    mut caps: Query<(&mut BorderColor, &mut BackgroundColor), (With<EnterCap>, Without<InputBox>, Without<Ring>, Without<Caret>, Without<HealthFill>, Without<ShieldFill>)>,
    time: Res<Time<Real>>,
) {
    if *panel != Panel::Survivor || game.state == State::Off {
        return;
    }
    let palette = Palette::of(&theme);
    for (mut text, mut color) in &mut rates {
        set_text(&mut text, &format!("{:.0} wpm", game.rate()));
        color.0 = palette.main;
    }
    for (mut text, mut color) in &mut times {
        set_text(&mut text, &format!("{}  ·  {} words", clock(game.elapsed as f64), game.words));
        color.0 = palette.dim;
    }
    for (mut text, mut color) in &mut inputs {
        set_text(&mut text, &game.input);
        color.0 = palette.main;
    }
    // The prompt blinks while playing, as a text field does.
    let lit = game.state == State::Playing && time.elapsed_secs().fract() < 0.55;
    for (mut visibility, mut color) in &mut carets {
        let wanted = if lit { Visibility::Inherited } else { Visibility::Hidden };
        if *visibility != wanted {
            *visibility = wanted;
        }
        color.0 = palette.main;
    }
    // Enter in green when it would hit a word, as the key to press in the lessons.
    let typed = answer_of(&game.input);
    let ready = !typed.is_empty() && game.foes.iter().any(|f| !f.targeted && f.word.answer == typed);
    for (mut border, mut background) in &mut caps {
        let (edge, fill) = if ready {
            (theme.color(&tokens::KEY_TARGET), theme.color(&tokens::KEY_TARGET).with_alpha(0.3))
        } else {
            (theme.color(&tokens::KEY_BORDER), theme.color(&tokens::KEY_BG))
        };
        *border = BorderColor::all(edge);
        background.0 = fill;
    }
    for (mut node, mut fill, parent, health) in &mut fills {
        let share = if health { game.health } else { game.shield } / FULL;
        let width = percent(100.0 * share.clamp(0.0, 1.0));
        if node.width != width {
            node.width = width;
        }
        let tone = if !health {
            palette.accent
        } else if share > 0.3 {
            palette.green
        } else {
            palette.red
        };
        fill.0 = tone;
        if let Some(parent) = parent
            && let Ok(mut track) = tracks.get_mut(parent.parent())
        {
            track.0 = tone.with_alpha(0.15);
        }
    }
    for (mut border, mut background) in &mut boxes {
        *border = BorderColor::all(palette.accent.mix(&palette.red, game.wrong));
        background.0 = palette.key_bg;
    }
    for mut color in &mut labels {
        color.0 = palette.dim;
    }
    // The ring: the shield's color while it holds, red when hit.
    let ring = if game.shield > 0.0 { palette.accent } else { palette.dim };
    for (mut border, mut background) in &mut rings {
        *border = BorderColor::all(ring.with_alpha(0.35).mix(&palette.red, game.hurt));
        background.0 = ring.with_alpha(0.06);
    }
}

/// The card of the pause and of the game over.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn show_card(
    game: Res<Game>,
    panel: Res<Panel>,
    theme: Res<UiTheme>,
    mut cards: Query<(&mut Node, &mut BorderColor, &mut BackgroundColor), With<Card>>,
    mut titles: Query<(&mut Text, &mut TextColor), (With<CardTitle>, Without<CardBody>, Without<CardButtonText>)>,
    mut bodies: Query<(&mut Text, &mut TextColor), (With<CardBody>, Without<CardButtonText>)>,
    mut labels: Query<(&CardButtonText, &mut Text, &mut TextColor)>,
    mut buttons: Query<&mut BackgroundColor, (With<CardButton>, Without<Card>)>,
    mut stars: Query<(Entity, &CardStar, &mut crate::icons::IconNode, &mut Node), Without<Card>>,
    mut commands: Commands,
) {
    if *panel != Panel::Survivor {
        return;
    }
    let palette = Palette::of(&theme);
    let shown = matches!(game.state, State::Paused | State::Over);
    let (title, body, button_names, grade) = card_texts(&game);
    for (mut node, mut border, mut background) in &mut cards {
        let display = if shown { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        *border = BorderColor::all(grade.map_or(palette.border, |g| theme.color(&g.token())));
        background.0 = palette.window;
    }
    if !shown {
        return;
    }
    for (mut text, mut color) in &mut titles {
        set_text(&mut text, &title);
        color.0 = grade.map_or(palette.main, |g| theme.color(&g.token()));
    }
    for (mut text, mut color) in &mut bodies {
        set_text(&mut text, &body);
        color.0 = palette.main;
    }
    for (CardButtonText(i), mut text, mut color) in &mut labels {
        set_text(&mut text, &button_names[*i]);
        color.0 = palette.main;
    }
    for mut background in &mut buttons {
        background.0 = theme.color(&feathers_tokens::BUTTON_BG);
    }
    let over = game.state == State::Over;
    let n_stars = grade.map_or(0, |g| g as usize + 1);
    for (entity, CardStar(i), mut icon, mut node) in &mut stars {
        let display = if over { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        let gained = *i < n_stars;
        let wanted = if gained { crate::icons::Icon::Star } else { crate::icons::Icon::StarEmpty };
        if icon.0 != wanted {
            icon.0 = wanted;
        }
        let tint = if gained { grade.map_or(feathers_tokens::TEXT_DIM, Grade::token) } else { feathers_tokens::TEXT_DIM };
        commands.entity(entity).insert(crate::icons::IconTint(tint));
    }
}

/// The card: its title, its body, its buttons, the grade of a game over.
fn card_texts(game: &Game) -> (String, String, [String; 2], Option<Grade>) {
    match game.state {
        State::Paused => ("Paused".into(), "Esc or Enter resumes".into(), ["Resume".into(), "Main menu".into()], None),
        State::Over => {
            let seconds = game.elapsed as f64;
            let grade = grade(seconds);
            let record = match game.best_before {
                Some(best) if seconds > best => format!("A new best, {} longer than {}.", clock(seconds - best), clock(best)),
                Some(best) => format!("Best {}.", clock(best)),
                None => "Your first game.".into(),
            };
            let title = match grade {
                Some(g) => format!("{} survived {}, {}", capitalize(game.kind.hero()), clock(seconds), g.name()),
                None => format!("{} down after {}", capitalize(game.kind.hero()), clock(seconds)),
            };
            let next = match grade {
                Some(Grade::Legendary) => String::new(),
                Some(Grade::Great) => format!(" {} for Legendary.", clock(GRADE_SECONDS[2])),
                Some(Grade::Good) => format!(" {} for Great.", clock(GRADE_SECONDS[1])),
                None => format!(" {} for Good.", clock(GRADE_SECONDS[0])),
            };
            let body = format!("{} words shot down, {}. {record}{next}", game.words, game.difficulty.name());
            (title, body, ["Play again".into(), "Main menu".into()], grade)
        }
        _ => (String::new(), String::new(), [String::new(), String::new()], None),
    }
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_word_appears_by_the_rate_the_bars_or_the_input() {
        for size in [Vec2::new(1280.0, 880.0), Vec2::new(900.0, 600.0), Vec2::new(1920.0, 1080.0)] {
            let zones = no_spawn(size);
            for i in 0..5000 {
                let width = (2 + i % 11) as f32 * LETTER_WIDTH;
                let point = spawn_point(size, width, fastrand::f32);
                let shape = word_box(point, width);
                for zone in zones {
                    assert!(zone.intersect(shape).is_empty(), "{point} in {zone:?} at {size}");
                }
                assert!(point.x >= 0.0 && point.y >= 0.0 && point.x <= size.x && point.y <= size.y);
            }
        }
    }

    fn game(kind: Kind) -> Game {
        let mut game = Game { size: Vec2::new(1280.0, 880.0), ..default() };
        let pool = match kind {
            Kind::Typing => english_words(&('a'..='z').collect::<Vec<_>>(), &[]),
            Kind::Hanzi => vec![Word { shown: "你好".into(), answer: "nihao".into(), ..Default::default() }],
        };
        game.start(kind, Difficulty::Normal, pool, None);
        game
    }

    #[test]
    fn a_word_typed_is_shot_down_and_another_one_empties_the_box() {
        let mut game = game(Kind::Typing);
        game.spawn(|| 0.3);
        let word = game.foes[0].word.answer.clone();
        game.input = "zzzz".into();
        game.fire();
        assert!(game.wrong > 0.0 && game.input.is_empty() && game.shots.is_empty());
        game.input = word;
        game.fire();
        assert_eq!(game.shots.len(), 2);
        for _ in 0..120 {
            game.step(1.0 / 60.0, || 0.99);
        }
        assert_eq!(game.words, 1);
        assert!(game.foes.iter().all(|f| f.id != 1));
    }

    #[test]
    fn a_long_word_shot_down_gives_more_shield_than_a_short_one() {
        let gained = |answer: &str| {
            let mut game = game(Kind::Typing);
            game.next_spawn = 1e9;
            game.since_hit = -1e9;
            game.shield = 0.0;
            game.pool = vec![Word { shown: answer.into(), answer: answer.into(), ..Default::default() }];
            game.spawn(|| 0.3);
            game.next_spawn = 1e9;
            game.input = answer.into();
            game.fire();
            for _ in 0..120 {
                game.step(1.0 / 60.0, || 0.99);
            }
            assert_eq!(game.words, 1);
            game.shield
        };
        let (short, long) = (gained("cat"), gained("elephant"));
        assert!(short > 0.0 && long > short, "{short} {long}");
    }

    #[test]
    fn the_words_hurt_the_shield_then_the_health_and_the_shield_comes_back() {
        let mut game = game(Kind::Hanzi);
        game.next_spawn = 1e9;
        game.spawn(|| 0.5);
        game.next_spawn = 1e9;
        // No shield back before the hit: from half to a quarter.
        game.since_hit = -1e9;
        let approach = difficulty::SURVIVOR_APPROACH_SECONDS[Difficulty::Normal.index()];
        for _ in 0..((approach + 1.0) * 60.0) as usize {
            game.step(1.0 / 60.0, || 0.5);
        }
        assert_eq!(game.shield, 25.0);
        assert_eq!(game.health, FULL);
        for _ in 0..(SHIELD_DELAY * 60.0 + 60.0) as usize {
            game.step(1.0 / 60.0, || 0.5);
        }
        assert!(game.shield > 25.0);
        // Hit after hit: the game is over.
        game.shield = 0.0;
        game.health = DAMAGE;
        game.since_hit = -1e9;
        game.next_spawn = 0.0;
        for _ in 0..((approach + 1.0) * 60.0) as usize {
            game.step(1.0 / 60.0, || 0.5);
        }
        assert_eq!(game.state, State::Over);
    }

    #[test]
    fn the_rate_rises_and_the_words_grow_longer() {
        let mut game = game(Kind::Typing);
        let start = game.rate();
        assert_eq!(start, difficulty::SURVIVOR_WPM[1]);
        assert!(game.pick(0.5).is_some_and(|w| w.shown.len() <= 3));
        game.elapsed = 120.0;
        assert_eq!(game.rate(), start + (120.0 / difficulty::SURVIVOR_RAMP_SECONDS).floor() as f64);
        assert_eq!(game.longest(), 7);
        let w = game.pick(0.5).unwrap();
        assert!((4..=7).contains(&w.shown.len()), "{}", w.shown);
    }

    #[test]
    fn the_records_keep_the_longest_games_and_grade_them() {
        let mut records = Vec::new();
        for i in 0..30 {
            keep(&mut records, Record { kind: Kind::Typing, seconds: i as f64, words: 0, difficulty: Difficulty::Normal, finished_at: 0 });
        }
        keep(&mut records, Record { kind: Kind::Hanzi, seconds: 5.0, words: 0, difficulty: Difficulty::Hard, finished_at: 0 });
        assert_eq!(records.iter().filter(|r| r.kind == Kind::Typing).count(), MAX_RECORDS);
        assert_eq!(records[0].seconds, 29.0);
        assert_eq!(records.iter().filter(|r| r.kind == Kind::Hanzi).count(), 1);
        assert_eq!(grade(59.0), None);
        assert_eq!(grade(60.0), Some(Grade::Good));
        assert_eq!(grade(200.0), Some(Grade::Great));
        assert_eq!(grade(300.0), Some(Grade::Legendary));
    }

    #[test]
    fn the_hanzi_words_are_answered_in_pinyin_without_tones() {
        assert_eq!(answer_of("nǐ hǎo"), "nihao");
        assert_eq!(answer_of("NiHao"), "nihao");
        let data = crate::hanzi::data::HanziData::load();
        let words = hanzi_pool(&Progress::default(), &data, true);
        assert!(words.len() >= 10);
        assert!(words.iter().all(|w| w.answer.chars().all(|c| c.is_ascii_lowercase()) && w.pinyin.is_some()));
    }

    #[test]
    fn the_pools_hold_the_words_learned_and_the_last_ones_are_fresh() {
        let data = crate::hanzi::data::HanziData::load();
        // A beginner: nothing learned, the first level fills the pool, all of it fresh.
        let mut progress = Progress::default();
        let pool = hanzi_pool(&progress, &data, false);
        assert!(pool.len() >= difficulty::SURVIVOR_MIN_POOL.min(data.levels[0].words.len()));
        assert!(pool.iter().all(|w| w.fresh));
        // Enough levels done to pass the floor, and five words of the next: the last three
        // learned are fresh, nothing from the levels ahead.
        let mut learned = 0;
        let mut level = 0;
        while learned < difficulty::SURVIVOR_MIN_POOL {
            progress.hanzi.levels_done.insert(level, 0);
            learned += data.levels[level].words.len();
            level += 1;
        }
        progress.hanzi.level = level;
        progress.hanzi.word = 5;
        learned += 5;
        let pool = hanzi_pool(&progress, &data, false);
        assert_eq!(pool.len(), learned);
        assert_eq!(pool.iter().filter(|w| w.fresh).count(), FRESH_HANZI);
        assert!(pool[learned - 1].fresh && !pool[0].fresh);

        // The marine: the letters of the lessons passed, the last lesson passed fresh.
        let grid = crate::klavaro::KbdGrid::qwerty_us();
        let pool = typing_pool(&Progress::default(), &grid);
        assert!(pool.len() >= difficulty::SURVIVOR_MIN_POOL, "{}", pool.len());
        let letters: std::collections::BTreeSet<char> = pool.iter().flat_map(|w| w.shown.chars()).collect();
        // The lessons ahead filled the pool: a few letters only, not the alphabet.
        assert!(letters.len() < 20, "{letters:?}");
        let mut progress = Progress::default();
        let pass = |progress: &mut Progress, lesson| {
            progress.current().sessions.push(crate::progress::Session {
                elapsed: 30.0,
                mode: crate::progress::ExerciseMode::Basic,
                lesson: Some(lesson),
                accuracy: 100.0,
                velocity: 60.0,
                fluidness: 80.0,
                finished_at: 0,
                quality: None,
                difficulty: Difficulty::Normal,
            });
        };
        for lesson in 1..=12 {
            pass(&mut progress, lesson);
        }
        let pool = typing_pool(&progress, &grid);
        let fresh_letters: Vec<char> = crate::klavaro::basic::new_chars(12, &grid);
        assert!(pool.iter().any(|w| w.fresh) && pool.iter().any(|w| !w.fresh));
        assert!(pool.iter().filter(|w| w.fresh).all(|w| w.shown.chars().any(|c| fresh_letters.contains(&c))));
        assert!(pool.iter().filter(|w| !w.fresh).all(|w| !w.shown.chars().any(|c| fresh_letters.contains(&c))));
        // The share: no fresh word at the start, one in ten on Normal after the ramp.
        let mut game = Game { size: Vec2::new(1280.0, 880.0), ..default() };
        game.start(Kind::Typing, Difficulty::Normal, pool, None);
        assert!(!game.pick(0.0).unwrap().fresh);
        game.elapsed = difficulty::SURVIVOR_NEW_SHARE_RAMP;
        assert!(game.pick(0.05).unwrap().fresh);
        assert!(!game.pick(0.5).unwrap().fresh);
    }

    #[test]
    fn the_pinyin_shows_always_on_novice_close_on_normal_never_on_hard() {
        let word = Word { shown: "你好".into(), answer: "nihao".into(), pinyin: Some("nǐ hǎo".into()), ..Default::default() };
        let foe = |left: f32| Foe { id: 1, word: word.clone(), pos: Vec2::new(400.0 * left, 0.0), from: 400.0, speed: 1.0, targeted: false, entity: None };
        let (far, close) = (foe(0.95), foe(0.2));
        assert!(far.pinyin_shown(Difficulty::Novice) && close.pinyin_shown(Difficulty::Novice));
        assert!(!far.pinyin_shown(Difficulty::Normal) && close.pinyin_shown(Difficulty::Normal));
        for hard in [Difficulty::Hard, Difficulty::Hardcore] {
            assert!(!far.pinyin_shown(hard) && !close.pinyin_shown(hard));
        }
    }
}
