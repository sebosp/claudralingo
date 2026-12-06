//! A staff of five lines with its clef and one note, the ledger lines it needs, and as a hint the
//! letters of the lines or the spaces (the mnemonics).
//!
//! The music font is Noto Music: its em is the height of the staff and the baseline of the clefs
//! is the bottom line.
use bevy::prelude::*;

use crate::guitar::music::{Clef, LETTERS, Spelled, staff_position};
use crate::guitar::ui::{Fonts, colors, label};

/// Half the distance between two lines: one step of the staff.
const HALF: f32 = 8.0;
const LINE_GAP: f32 = 2.0 * HALF;
/// The highest and the lowest positions drawn, 0 is the bottom line.
const TOP: i32 = 16;
const BOTTOM: i32 = -10;
const PAD: f32 = 6.0;
const WIDTH: f32 = 300.0;
const LINES_LEFT: f32 = 12.0;
/// The lines stop there, the mnemonic letters are right of them.
const LINES_RIGHT: f32 = 232.0;
const NOTE_X: f32 = 150.0;
/// The music font size, the em is the staff height.
const MUSIC_SIZE: f32 = 4.0 * LINE_GAP;
/// The baseline of a text line from its top, in ems, measured on the screen.
const BASELINE: f32 = 1.10;

#[derive(Component)]
pub struct StaffView {
    pub clef: Clef,
}

/// Which letters to write next to the staff, as a hint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Letters {
    #[default]
    None,
    Lines,
    Spaces,
    /// Lines and spaces, the note's letter highlighted.
    All,
}

#[derive(Debug, Clone, Default)]
pub struct StaffDrawing {
    /// The written note.
    pub note: Option<Spelled>,
    /// The other written notes beside it: the other octaves.
    pub more: Vec<Spelled>,
    pub color: Option<Color>,
    pub letters: Letters,
}

fn y_of(position: i32) -> f32 {
    PAD + (TOP - position) as f32 * HALF
}

pub fn spawn_staff(parent: &mut ChildSpawnerCommands, clef: Clef) {
    parent.spawn((
        Node { width: px(WIDTH), height: px(y_of(BOTTOM) + PAD), border_radius: BorderRadius::all(px(8)), flex_shrink: 0.0, ..default() },
        BackgroundColor(colors::paper()),
        StaffView { clef },
        Pickable::IGNORE,
    ));
}

fn line(left: f32, top: f32, width: f32, height: f32, color: Color) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top - height / 2.0),
            width: px(width),
            height: px(height),
            ..default()
        },
        BackgroundColor(color),
        Pickable::IGNORE,
    )
}

/// A text placed with its baseline at `baseline`.
fn glyph(text: &str, left: f32, baseline: f32, size: f32, font: TextFont, color: Color) -> impl Bundle {
    (
        Node { position_type: PositionType::Absolute, left: px(left), top: px(baseline - BASELINE * size), ..default() },
        Text::new(text),
        font,
        TextColor(color),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// Redraws a staff.
pub fn draw_staff(commands: &mut Commands, staff: (Entity, &StaffView), drawing: &StaffDrawing, fonts: &Fonts) {
    let (entity, view) = staff;
    let clef = view.clef;
    commands.entity(entity).despawn_children();
    commands.entity(entity).with_children(|s| {
        for l in 0..5 {
            s.spawn(line(LINES_LEFT, y_of(2 * l), LINES_RIGHT - LINES_LEFT, 1.5, colors::ink()));
        }
        // The clefs sit with their baseline on the bottom line.
        s.spawn(glyph(clef.glyph(), LINES_LEFT + 4.0, y_of(0), MUSIC_SIZE, fonts.music(MUSIC_SIZE), colors::ink()));
        if drawing.letters != Letters::None {
            spawn_letters(s, clef, drawing, fonts);
        }
        let Some(note) = drawing.note else {
            return;
        };
        let color = drawing.color.unwrap_or(colors::ink());
        // The note, and the other octaves beside it, centered on the place of one note.
        let notes: Vec<Spelled> = std::iter::once(note).chain(drawing.more.iter().copied()).collect();
        let spacing = 40.0;
        let first_x = NOTE_X - (notes.len() - 1) as f32 * spacing / 2.0;
        for (k, note) in notes.into_iter().enumerate() {
            spawn_note(s, clef, note, first_x + k as f32 * spacing, color, fonts);
        }
    });
}

/// A whole note on the staff with its ledger lines and its accidental.
fn spawn_note(s: &mut ChildSpawnerCommands, clef: Clef, note: Spelled, x: f32, color: Color, fonts: &Fonts) {
    let position = staff_position(clef, note);
    // The ledger lines, below or above the staff.
    let ledgers: Vec<i32> = if position < 0 {
        (position..0).filter(|p| p % 2 == 0).collect()
    } else if position > 8 {
        (9..=position).filter(|p| p % 2 == 0).collect()
    } else {
        vec![]
    };
    for p in ledgers {
        s.spawn(line(x - 8.0, y_of(p), 38.0, 1.5, colors::ink()));
    }
    // A whole note: a tilted ring.
    let (w, h) = (22.0, 15.0);
    s.spawn((
        Node {
            position_type: PositionType::Absolute,
            left: px(x),
            top: px(y_of(position) - h / 2.0),
            width: px(w),
            height: px(h),
            border: UiRect::axes(px(4.5), px(2.5)),
            border_radius: BorderRadius::MAX,
            ..default()
        },
        BorderColor::all(color),
        UiTransform { rotation: Rot2::degrees(-25.0), ..default() },
        Pickable::IGNORE,
    ));
    if let Some(accidental) = note.accidental_glyph() {
        s.spawn(glyph(accidental, x - 22.0, y_of(position), MUSIC_SIZE, fonts.music(MUSIC_SIZE), color));
    }
}

/// The letters of the lines and the spaces right of the staff, the note's letter in color.
fn spawn_letters(s: &mut ChildSpawnerCommands, clef: Clef, drawing: &StaffDrawing, fonts: &Fonts) {
    let bottom_letter = (clef.bottom_line() % 7) as usize;
    let note_position = drawing.note.map(|n| staff_position(clef, n));
    for p in -1..=9 {
        let on_line = p % 2 == 0;
        let shown = match drawing.letters {
            Letters::Lines => on_line && (0..=8).contains(&p),
            Letters::Spaces => !on_line && (1..=7).contains(&p),
            Letters::All => true,
            Letters::None => false,
        };
        if !shown {
            continue;
        }
        let letter = LETTERS[(bottom_letter as i32 + p).rem_euclid(7) as usize];
        let color = if note_position == Some(p) { colors::bad() } else { colors::reveal() };
        // The lines in one column, the spaces in the next, with a tick to their line or space.
        let x = if on_line { LINES_RIGHT + 8.0 } else { LINES_RIGHT + 30.0 };
        s.spawn((
            Node { position_type: PositionType::Absolute, left: px(x), top: px(y_of(p) - 8.0), ..default() },
            label(letter.to_string(), fonts.bold(13.0), color),
        ));
        if on_line {
            s.spawn(line(LINES_RIGHT, y_of(p), 6.0, 1.0, color));
        } else {
            s.spawn(line(LINES_RIGHT + 2.0, y_of(p), 26.0, 1.0, color.with_alpha(0.5)));
        }
    }
}

/// The length of a note on the score: whole and half notes are white, the shorter ones black,
/// the eighths with one flag and the sixteenths with two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoteValue {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
}

impl NoteValue {
    /// The note of a drill played `per_beat` notes to a quarter-note beat.
    pub fn per_beat(per_beat: u8) -> NoteValue {
        match per_beat {
            0 | 1 => NoteValue::Quarter,
            2 | 3 => NoteValue::Eighth,
            _ => NoteValue::Sixteenth,
        }
    }

    /// The note closest to a length in quarter notes.
    pub fn of_quarters(quarters: f32) -> NoteValue {
        if quarters >= 3.5 {
            NoteValue::Whole
        } else if quarters >= 1.75 {
            NoteValue::Half
        } else if quarters >= 0.875 {
            NoteValue::Quarter
        } else if quarters >= 0.375 {
            NoteValue::Eighth
        } else {
            NoteValue::Sixteenth
        }
    }

    fn white(self) -> bool {
        matches!(self, NoteValue::Whole | NoteValue::Half)
    }

    fn flags(self) -> usize {
        match self {
            NoteValue::Eighth => 1,
            NoteValue::Sixteenth => 2,
            _ => 0,
        }
    }
}

/// A note of the score, in one column under the tablature.
#[derive(Debug, Clone, Copy)]
pub struct ScoreNote {
    /// The written note.
    pub note: Spelled,
    pub value: NoteValue,
    pub color: Color,
    /// A bar line before the note.
    pub bar_before: bool,
}

/// The score under the tablature of a drill: the staff the whole width, a clef in the gutter of
/// the string names, then one column per column of the tablature.
#[derive(Component)]
pub struct ScoreView {
    pub clef: Clef,
    /// The highest and the lowest positions with room, for every note of the drill: the height
    /// stays the same while the notes go by.
    pub top: i32,
    pub bottom: i32,
}

/// Half the distance between two lines of the score.
const SCORE_HALF: f32 = 7.0;
const SCORE_MUSIC: f32 = 8.0 * SCORE_HALF;
/// The notehead.
const HEAD_W: f32 = 16.0;
const HEAD_H: f32 = 12.0;
/// The stem, three and a half spaces.
const STEM: i32 = 7;

impl ScoreView {
    /// The room for the notes at these positions, their stems and the staff.
    pub fn new(clef: Clef, positions: impl IntoIterator<Item = i32>) -> ScoreView {
        let (mut low, mut high) = (0, 8);
        for p in positions {
            low = low.min(p);
            high = high.max(p);
        }
        // The stems go up from the notes under the middle line, down from the others.
        ScoreView { clef, top: high.max(STEM + 3) + 2, bottom: low.min(8 - STEM - 3) - 2 }
    }

    pub fn height(&self) -> f32 {
        (self.top - self.bottom) as f32 * SCORE_HALF + 2.0 * PAD
    }

    fn y(&self, position: i32) -> f32 {
        PAD + (self.top - position) as f32 * SCORE_HALF
    }
}

/// An empty score; [`draw_score`] fills it.
pub fn spawn_score(parent: &mut ChildSpawnerCommands, view: ScoreView) {
    let height = view.height();
    parent.spawn((
        Node { width: percent(100), height: px(height), flex_direction: FlexDirection::Row, flex_shrink: 0.0, ..default() },
        view,
        Pickable::IGNORE,
    ));
}

/// Redraws a score: the clef in a gutter of `gutter` pixels, then a column for each entry of
/// `columns` (empty past the end of the drill), the column `current` on a background of
/// `current_bg`, as in the tablature over it.
pub fn draw_score(
    commands: &mut Commands,
    (entity, view): (Entity, &ScoreView),
    gutter: f32,
    columns: &[Option<ScoreNote>],
    current: Option<usize>,
    current_bg: Color,
    fonts: &Fonts,
) {
    let lines = |cell: &mut ChildSpawnerCommands| {
        for l in 0..5 {
            cell.spawn((
                Node { position_type: PositionType::Absolute, left: px(0), width: percent(100), top: px(view.y(2 * l) - 0.75), height: px(1.5), ..default() },
                BackgroundColor(colors::ink()),
                Pickable::IGNORE,
            ));
        }
    };
    commands.entity(entity).despawn_children();
    commands.entity(entity).with_children(|s| {
        s.spawn((Node { width: px(gutter), height: percent(100), flex_shrink: 0.0, ..default() }, Pickable::IGNORE)).with_children(|g| {
            lines(g);
            g.spawn(glyph(view.clef.glyph(), 2.0, view.y(0), SCORE_MUSIC, fonts.music(SCORE_MUSIC), colors::ink()));
        });
        for (i, note) in columns.iter().enumerate() {
            let bg = if current == Some(i) { current_bg } else { Color::NONE };
            s.spawn((Node { flex_grow: 1.0, flex_basis: px(0), height: percent(100), ..default() }, BackgroundColor(bg), Pickable::IGNORE))
                .with_children(|cell| {
                    lines(cell);
                    if let Some(note) = note {
                        spawn_score_note(cell, view, note, fonts);
                    }
                });
        }
    });
}

/// A note centered in its column: ledger lines, accidental, head, stem and flags.
fn spawn_score_note(cell: &mut ChildSpawnerCommands, view: &ScoreView, note: &ScoreNote, fonts: &Fonts) {
    let at = |left_from_center: f32, top: f32, width: f32, height: f32| Node {
        position_type: PositionType::Absolute,
        left: percent(50),
        margin: UiRect::left(px(left_from_center)),
        top: px(top),
        width: px(width),
        height: px(height),
        ..default()
    };
    let color = note.color;
    let position = staff_position(view.clef, note.note);
    if note.bar_before {
        cell.spawn((
            Node { position_type: PositionType::Absolute, left: px(0), top: px(view.y(8)), width: px(1.5), height: px(8.0 * SCORE_HALF), ..default() },
            BackgroundColor(colors::ink()),
            Pickable::IGNORE,
        ));
    }
    let ledgers: Vec<i32> = if position < 0 {
        (position..0).filter(|p| p % 2 == 0).collect()
    } else if position > 8 {
        (9..=position).filter(|p| p % 2 == 0).collect()
    } else {
        vec![]
    };
    for p in ledgers {
        cell.spawn((at(-HEAD_W / 2.0 - 5.0, view.y(p) - 0.75, HEAD_W + 10.0, 1.5), BackgroundColor(colors::ink()), Pickable::IGNORE));
    }
    if let Some(accidental) = note.note.accidental_glyph() {
        let size = SCORE_MUSIC;
        cell.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: percent(50),
                margin: UiRect::left(px(-HEAD_W / 2.0 - 15.0)),
                top: px(view.y(position) - BASELINE * size),
                ..default()
            },
            Text::new(accidental),
            fonts.music(size),
            TextColor(color),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ));
    }
    // The head, tilted; a white note is a ring.
    let mut head = cell.spawn((
        Node { border_radius: BorderRadius::MAX, ..at(-HEAD_W / 2.0, view.y(position) - HEAD_H / 2.0, HEAD_W, HEAD_H) },
        UiTransform { rotation: Rot2::degrees(-20.0), ..default() },
        Pickable::IGNORE,
    ));
    if note.value.white() {
        head.insert((
            Node {
                border_radius: BorderRadius::MAX,
                border: UiRect::axes(px(3.5), px(2.0)),
                ..at(-HEAD_W / 2.0, view.y(position) - HEAD_H / 2.0, HEAD_W, HEAD_H)
            },
            BorderColor::all(color),
        ));
    } else {
        head.insert(BackgroundColor(color));
    }
    if note.value == NoteValue::Whole {
        return;
    }
    // The stem on the right going up under the middle line, on the left going down from it.
    let up = position < 4;
    let length = STEM as f32 * SCORE_HALF;
    let (x, top) = if up { (HEAD_W / 2.0 - 1.5, view.y(position) - length) } else { (-HEAD_W / 2.0, view.y(position)) };
    cell.spawn((at(x, top, 1.5, length), BackgroundColor(color), Pickable::IGNORE));
    // The flags from the end of the stem, to the right.
    for k in 0..note.value.flags() {
        let step = 6.0 * k as f32;
        let (y, angle) = if up { (top + 4.0 + step, 50.0) } else { (top + length - 6.0 - step, -50.0) };
        cell.spawn((
            at(x + 1.0, y, 10.0, 2.5),
            BackgroundColor(color),
            UiTransform { rotation: Rot2::degrees(angle), ..default() },
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod score_tests {
    use super::*;

    #[test]
    fn the_lengths_of_the_score_follow_the_quarters() {
        assert_eq!(NoteValue::of_quarters(4.0), NoteValue::Whole);
        assert_eq!(NoteValue::of_quarters(2.0), NoteValue::Half);
        assert_eq!(NoteValue::of_quarters(1.0), NoteValue::Quarter);
        assert_eq!(NoteValue::of_quarters(0.5), NoteValue::Eighth);
        assert_eq!(NoteValue::of_quarters(0.25), NoteValue::Sixteenth);
        assert_eq!(NoteValue::per_beat(1), NoteValue::Quarter);
        assert_eq!(NoteValue::per_beat(2), NoteValue::Eighth);
        assert_eq!(NoteValue::per_beat(4), NoteValue::Sixteenth);
    }

    #[test]
    fn the_score_has_room_for_the_lowest_and_highest_notes_and_their_stems() {
        let view = ScoreView::new(Clef::Bass, [-6, 3, 13]);
        assert!(view.bottom <= -6 - 2 && view.top >= 13 + 2);
        // A stem goes up 7 positions from a note under the middle line.
        assert!(view.top >= 3 + STEM);
        let plain = ScoreView::new(Clef::Bass, [4]);
        assert!(plain.bottom <= 8 - STEM && plain.top >= STEM + 3);
    }
}
