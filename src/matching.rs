//! Match: the words marked in the texts ([`crate::vocab`]) and their English, five pairs at a
//! time, as Quizlet's Match and Duolingo's pairs. The Dutch words are numbered 1 to 5 on the
//! left, the English lettered a to e on the right: a number then a letter (or a click on each)
//! makes a pair. A word matched at the first try goes up a level, a miss takes it back to 0 and
//! it comes back sooner. Three rounds, the weakest words first; the sentence each word came
//! from shows under the board once it is matched.
//!
//! The game is the panel [`Panel::Match`]: it reads the keyboard itself. Esc twice leaves it.
use bevy::feathers::theme::{ThemeBackgroundColor, ThemeBorderColor, ThemeTextColor, ThemedText};
use bevy::feathers::tokens as feathers_tokens;
use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::picking::events::PointerClick;
use bevy::prelude::*;

use crate::lessons::Grade;
use crate::theme::tokens;
use crate::ui::Panel;
use crate::vocab::{KNOWN, Vocab};

/// The pairs of a round.
pub const PAIRS: usize = 5;
/// The rounds of a game.
const ROUNDS: usize = 3;
/// The share of the pairs at the first try to pass, as the word games of the hanzi.
const GOAL: f64 = 80.0;
/// A wrong pair shows red this long.
const WRONG_SECONDS: f32 = 0.5;
/// The keys of the right column.
const LETTERS: [char; PAIRS] = ['a', 'b', 'c', 'd', 'e'];

/// Opens the panel with a new game.
#[derive(Message, Debug, Clone, Copy, Default)]
pub struct StartMatch;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Left,
    Right,
}

/// A card chosen, by a key or a click.
#[derive(Message, Debug, Clone, Copy)]
struct Choose(Side, usize);

/// A game.
#[derive(Resource, Default)]
pub struct Game {
    /// The words of the game, by their place in [`Vocab::words`], round after round.
    words: Vec<usize>,
    round: usize,
    /// The right column: the pair of each card.
    right: Vec<usize>,
    matched: Vec<bool>,
    /// The words of the game missed at least once.
    missed: Vec<bool>,
    left_chosen: Option<usize>,
    right_chosen: Option<usize>,
    /// The two cards of a wrong pair, red for a moment.
    wrong: Option<(usize, usize, f32)>,
    /// The word whose sentence shows under the board.
    context: Option<usize>,
    started: f64,
    finished: Option<f64>,
    /// The board is to be drawn again.
    dirty: bool,
}

impl Game {
    /// The words of the current round, by their place in `words`.
    fn round_range(&self) -> std::ops::Range<usize> {
        let start = (self.round * PAIRS).min(self.words.len());
        start..(start + PAIRS).min(self.words.len())
    }

    fn start_round(&mut self) {
        let n = self.round_range().len();
        self.right = (0..n).collect();
        // Never in the same order as the left column, when there are two pairs or more.
        while n > 1 && self.right.iter().enumerate().all(|(i, r)| i == *r) {
            fastrand::shuffle(&mut self.right);
        }
        self.matched = vec![false; n];
        self.left_chosen = None;
        self.right_chosen = None;
        self.wrong = None;
        self.dirty = true;
    }

    /// The share of the words matched at the first try, in %.
    fn accuracy(&self) -> f64 {
        if self.words.is_empty() {
            return 0.0;
        }
        100.0 * self.missed.iter().filter(|m| !**m).count() as f64 / self.words.len() as f64
    }
}

/// The words of a game: the weakest first, then the ones played longest ago; the ones known
/// well only when there are not enough others.
pub fn pick(vocab: &Vocab, n: usize) -> Vec<usize> {
    let mut playable: Vec<usize> =
        (0..vocab.words.len()).filter(|i| vocab.words[*i].english.as_deref().is_some_and(|e| !e.is_empty())).collect();
    playable.sort_by_key(|i| {
        let w = &vocab.words[*i];
        (w.level >= KNOWN, w.level, w.last)
    });
    playable.truncate(n);
    // Mixed, so that a round is not all of one level.
    fastrand::shuffle(&mut playable);
    playable
}

pub struct MatchingPlugin;

impl Plugin for MatchingPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Game>().add_message::<StartMatch>().add_message::<Choose>().add_systems(
            Update,
            (start, read_keys, choose, tick, draw).chain().after(crate::game::GameSystems),
        );
    }
}

#[derive(Component)]
struct MatchRoot;

#[derive(Component)]
struct Board;

#[derive(Component)]
struct Card;

#[derive(Component)]
struct ContextText(bool);

#[derive(Component)]
struct RoundBar;

fn start(
    mut starts: MessageReader<StartMatch>,
    mut game: ResMut<Game>,
    vocab: Res<Vocab>,
    time: Res<Time<Real>>,
    mut panel: ResMut<Panel>,
    roots: Query<Entity, With<MatchRoot>>,
    mut commands: Commands,
) {
    if starts.read().count() == 0 {
        // Another panel ends the game.
        if *panel != Panel::Match {
            for root in &roots {
                commands.entity(root).try_despawn();
            }
        }
        return;
    }
    let words = pick(&vocab, PAIRS * ROUNDS);
    *game = Game { missed: vec![false; words.len()], words, started: time.elapsed_secs_f64(), ..default() };
    game.start_round();
    *panel = Panel::Match;
    if roots.is_empty() {
        spawn_root(&mut commands);
    }
}

fn spawn_root(commands: &mut Commands) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(24), px(20)),
                row_gap: px(20),
                ..default()
            },
            ThemeBackgroundColor(feathers_tokens::WINDOW_BG),
            GlobalZIndex(60),
            MatchRoot,
        ))
        .observe(|_: On<PointerClick>, game: Res<Game>, mut starts: MessageWriter<StartMatch>| {
            // The results: a click goes on with a new game.
            if game.finished.is_some() {
                starts.write(StartMatch);
            }
        })
        .id();
    // The progress of the game, as the bar of the exercises.
    let track = commands
        .spawn((
            Node { width: percent(100), max_width: px(900), height: px(6), border_radius: BorderRadius::all(px(3)), ..default() },
            ThemeBackgroundColor(tokens::PROGRESS_TRACK),
            ChildOf(root),
        ))
        .id();
    commands.spawn((
        Node { width: percent(0), height: percent(100), border_radius: BorderRadius::all(px(3)), ..default() },
        ThemeBackgroundColor(tokens::PROGRESS_BAR),
        RoundBar,
        ChildOf(track),
    ));
    commands.spawn((
        Node {
            width: percent(100),
            max_width: px(900),
            flex_grow: 1.0,
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: px(48),
            ..default()
        },
        Board,
        ChildOf(root),
    ));
    // The sentence of the word matched last, and its English: a fixed place, nothing jumps.
    let context = commands
        .spawn((
            Node { width: percent(100), max_width: px(900), min_height: px(96), flex_direction: FlexDirection::Column, row_gap: px(6), ..default() },
            ChildOf(root),
        ))
        .id();
    for english in [false, true] {
        commands.spawn((
            Text::new(""),
            TextFont { font_size: FontSize::Px(if english { 17.0 } else { 21.0 }), ..default() },
            ThemedText,
            ThemeTextColor(if english { feathers_tokens::TEXT_DIM } else { feathers_tokens::TEXT_MAIN }),
            ContextText(english),
            ChildOf(context),
        ));
    }
}

/// The keys of the game: 1-5 the left column, a-e the right one, Enter after the results, Esc
/// twice leaves.
fn read_keys(
    mut events: MessageReader<KeyboardInput>,
    mut panel: ResMut<Panel>,
    game: Res<Game>,
    time: Res<Time<Real>>,
    mut second: ResMut<crate::home::SecondEscape>,
    mut chooses: MessageWriter<Choose>,
    mut starts: MessageWriter<StartMatch>,
) {
    if *panel != Panel::Match {
        events.clear();
        return;
    }
    for event in events.read() {
        if event.state != ButtonState::Pressed || event.repeat {
            continue;
        }
        if event.logical_key == Key::Escape {
            // A card of the main menu since 2026-11-27: back to it.
            if second.pressed(time.elapsed_secs_f64(), "leave the game") {
                *panel = Panel::Home;
            }
            continue;
        }
        if game.finished.is_some() {
            if event.logical_key == Key::Enter || event.logical_key == Key::Space {
                starts.write(StartMatch);
            }
            continue;
        }
        let Some(c) = event.text.as_deref().and_then(|t| t.chars().next()) else {
            continue;
        };
        let c = c.to_ascii_lowercase();
        if let Some(d) = c.to_digit(10).filter(|d| (1..=PAIRS as u32).contains(d)) {
            chooses.write(Choose(Side::Left, d as usize - 1));
        } else if let Some(i) = LETTERS.iter().position(|l| *l == c) {
            chooses.write(Choose(Side::Right, i));
        }
    }
}

/// A card chosen: with one of the other side, a pair, right or wrong.
fn choose(mut chooses: MessageReader<Choose>, mut game: ResMut<Game>, mut vocab: ResMut<Vocab>, time: Res<Time<Real>>) {
    for Choose(side, slot) in chooses.read() {
        let n = game.round_range().len();
        if game.finished.is_some() || *slot >= n {
            continue;
        }
        let pair_of_card = |game: &Game| match side {
            Side::Left => *slot,
            Side::Right => game.right[*slot],
        };
        if game.matched[pair_of_card(&game)] {
            continue;
        }
        match side {
            Side::Left => game.left_chosen = Some(*slot),
            Side::Right => game.right_chosen = Some(*slot),
        }
        game.dirty = true;
        let (Some(left), Some(right)) = (game.left_chosen, game.right_chosen) else {
            continue;
        };
        game.left_chosen = None;
        game.right_chosen = None;
        let first = game.round_range().start;
        if game.right[right] == left {
            game.matched[left] = true;
            game.context = Some(game.words[first + left]);
        } else {
            // Both words were confused: both come back sooner.
            game.missed[first + left] = true;
            let other = game.right[right];
            game.missed[first + other] = true;
            game.wrong = Some((left, right, WRONG_SECONDS));
        }
        if game.matched.iter().all(|m| *m) {
            game.round += 1;
            if game.round_range().is_empty() {
                finish(&mut game, &mut vocab, time.elapsed_secs_f64());
                vocab.save();
            } else {
                game.start_round();
            }
        }
    }
}

/// The game done: the levels of the words.
fn finish(game: &mut Game, vocab: &mut Vocab, now: f64) {
    game.finished = Some(now - game.started);
    let stamp = crate::vocab::now();
    for (k, i) in game.words.iter().enumerate() {
        let Some(word) = vocab.words.get_mut(*i) else {
            continue;
        };
        word.level = if game.missed[k] { 0 } else { (word.level + 1).min(KNOWN) };
        word.plays += 1;
        word.last = stamp;
    }
    game.dirty = true;
}

/// The red of a wrong pair fades after a moment.
fn tick(mut game: ResMut<Game>, time: Res<Time<Real>>) {
    if let Some((left, right, remaining)) = game.wrong {
        let remaining = remaining - time.delta_secs();
        if remaining > 0.0 {
            game.bypass_change_detection().wrong = Some((left, right, remaining));
        } else {
            game.wrong = None;
            game.dirty = true;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw(
    mut game: ResMut<Game>,
    vocab: Res<Vocab>,
    boards: Query<Entity, With<Board>>,
    mut bars: Query<&mut Node, With<RoundBar>>,
    mut contexts: Query<(&mut Text, &ContextText)>,
    asset_server: Res<AssetServer>,
    mut commands: Commands,
) {
    if !game.dirty {
        return;
    }
    game.dirty = false;
    let Ok(board) = boards.single() else {
        return;
    };
    commands.entity(board).despawn_children();
    let bold = TextFont {
        font: bevy::text::FontSource::Handle(asset_server.load(bevy::feathers::constants::fonts::BOLD)),
        font_size: FontSize::Px(24.0),
        ..default()
    };
    let total = game.words.len().max(1);
    let done = (game.round * PAIRS).min(total) + if game.finished.is_some() { 0 } else { game.matched.iter().filter(|m| **m).count() };
    for mut bar in &mut bars {
        bar.width = percent(100.0 * done.min(total) as f32 / total as f32);
    }
    // The sentence of the word matched last.
    let context = game.context.and_then(|i| vocab.words.get(i));
    for (mut text, english) in &mut contexts {
        let wanted = match (context, english.0) {
            (Some(w), false) => w.sentence.clone(),
            (Some(w), true) => w.sentence_english.clone().unwrap_or_default(),
            (None, _) => String::new(),
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
    if game.words.len() < 2 {
        commands.spawn((
            Text::new(
                "Mark the words you do not know: in a book or a text in Dutch, with the translation shown \
                 (the keyboard folded), click a word, or drag across words that go together. Its English and its sentence are kept for this game.",
            ),
            TextFont { font_size: FontSize::Px(20.0), ..default() },
            ThemedText,
            ThemeTextColor(feathers_tokens::TEXT_MAIN),
            Node { max_width: px(640), ..default() },
            ChildOf(board),
        ));
        return;
    }
    if let Some(seconds) = game.finished {
        let accuracy = game.accuracy();
        let first = game.missed.iter().filter(|m| !**m).count();
        let column = commands
            .spawn((Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Center, row_gap: px(14), ..default() }, ChildOf(board)))
            .id();
        let grade = Grade::of(accuracy, GOAL);
        let (stars, token) = match grade {
            Some(g) => ("★".repeat(g as usize + 1) + &"☆".repeat(2 - g as usize), g.token()),
            None => ("☆☆☆".to_string(), feathers_tokens::TEXT_DIM),
        };
        commands.spawn((Text::new(stars), TextFont { font_size: FontSize::Px(48.0), ..default() }, ThemedText, ThemeTextColor(token), ChildOf(column)));
        commands.spawn((
            Text::new(format!("{first} of {} words at the first try, {accuracy:.0}% (goal {GOAL:.0}%), in {seconds:.0} s", game.words.len())),
            TextFont { font_size: FontSize::Px(22.0), ..default() },
            ThemedText,
            ThemeTextColor(feathers_tokens::TEXT_MAIN),
            ChildOf(column),
        ));
        let known = vocab.words.iter().filter(|w| w.level >= KNOWN).count();
        commands.spawn((
            Text::new(format!("{} words marked, {known} known well", vocab.words.len())),
            TextFont { font_size: FontSize::Px(17.0), ..default() },
            ThemedText,
            ThemeTextColor(feathers_tokens::TEXT_DIM),
            ChildOf(column),
        ));
        return;
    }
    let range = game.round_range();
    for side in [Side::Left, Side::Right] {
        let column = commands
            .spawn((Node { flex_direction: FlexDirection::Column, row_gap: px(14), width: px(360), ..default() }, ChildOf(board)))
            .id();
        for slot in 0..range.len() {
            let pair = if side == Side::Left { slot } else { game.right[slot] };
            let word = &vocab.words[game.words[range.start + pair]];
            let label = if side == Side::Left { word.base().to_string() } else { word.english.clone().unwrap_or_default() };
            let key = if side == Side::Left { char::from_digit(slot as u32 + 1, 10).unwrap_or('?') } else { LETTERS[slot] };
            let matched = game.matched[pair];
            let chosen = match side {
                Side::Left => game.left_chosen == Some(slot),
                Side::Right => game.right_chosen == Some(slot),
            };
            let wrong = game.wrong.is_some_and(|(l, r, _)| if side == Side::Left { l == slot } else { r == slot });
            let border = if wrong {
                tokens::CHAR_WRONG
            } else if matched {
                tokens::GRADE_GOOD
            } else if chosen {
                tokens::CURSOR
            } else {
                tokens::KEY_BORDER
            };
            let card = commands
                .spawn((
                    Node {
                        height: px(64),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: px(16),
                        padding: UiRect::axes(px(14), px(0)),
                        border: UiRect::all(px(if chosen || wrong { 3 } else { 2 })),
                        border_radius: BorderRadius::all(px(12)),
                        ..default()
                    },
                    ThemeBackgroundColor(if wrong { tokens::CHAR_WRONG_BG } else { tokens::KEY_BG }),
                    ThemeBorderColor(border),
                    // A pair matched keeps its place, faded: nothing moves.
                    if matched { Visibility::Hidden } else { Visibility::Inherited },
                    Card,
                    ChildOf(column),
                ))
                .observe(move |_: On<PointerClick>, mut chooses: MessageWriter<Choose>| {
                    chooses.write(Choose(side, slot));
                })
                .id();
            // The key, as a small keycap.
            let cap = commands
                .spawn((
                    Node {
                        width: px(32),
                        height: px(32),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: UiRect { bottom: px(3), ..UiRect::all(px(1)) },
                        border_radius: BorderRadius::all(px(6)),
                        ..default()
                    },
                    ThemeBorderColor(tokens::KEY_BORDER),
                    Pickable::IGNORE,
                    ChildOf(card),
                ))
                .id();
            commands.spawn((
                Text::new(key.to_string()),
                TextFont { font_size: FontSize::Px(17.0), ..default() },
                ThemedText,
                ThemeTextColor(tokens::KEY_TEXT),
                Pickable::IGNORE,
                ChildOf(cap),
            ));
            commands.spawn((
                Text::new(label),
                if side == Side::Left { bold.clone() } else { TextFont { font_size: FontSize::Px(22.0), ..default() } },
                ThemedText,
                ThemeTextColor(feathers_tokens::TEXT_MAIN),
                Pickable::IGNORE,
                ChildOf(card),
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocab::Word;

    fn word(w: &str, level: u8, last: u64) -> Word {
        Word { word: w.into(), language: "nl".into(), english: Some(format!("{w}-en")), level, last, ..Default::default() }
    }

    #[test]
    fn the_weakest_words_first_and_the_known_last() {
        let vocab = Vocab {
            words: vec![word("kat", KNOWN, 0), word("hond", 2, 0), word("huis", 0, 50), word("boom", 0, 10), Word { english: None, ..word("x", 0, 0) }],
            ..Default::default()
        };
        let mut picked = pick(&vocab, 3);
        picked.sort();
        assert_eq!(picked, vec![1, 2, 3]);
        assert_eq!(pick(&vocab, 10).len(), 4);
    }

    #[test]
    fn a_miss_takes_both_words_back() {
        let mut vocab = Vocab { words: (0..5).map(|i| word(&format!("w{i}"), 2, 0)).collect(), ..Default::default() };
        let mut game = Game { words: vec![0, 1, 2, 3, 4], missed: vec![false; 5], ..default() };
        game.start_round();
        game.missed[1] = true;
        finish(&mut game, &mut vocab, 10.0);
        assert_eq!(vocab.words[0].level, 3);
        assert_eq!(vocab.words[1].level, 0);
        assert_eq!(game.accuracy(), 80.0);
    }
}
