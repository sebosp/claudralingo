//! A tuner: the note the microphone hears with a needle for the cents. In the settings it tunes
//! the strings: the needle shows how far the closest open string of the tuning is. In a drill the
//! needle shows how far the note to play is, sharp or flat, see [`Guide`].
use bevy::prelude::*;

use crate::guitar::audio::{Mic, MicStatus};
use crate::guitar::music::{midi_name, midi_to_hz};
use crate::guitar::screens::Expected;
use crate::guitar::settings::Settings;
use crate::guitar::ui::{Fonts, colors, label};

/// The cents at the ends of the needle.
const RANGE: f32 = 50.0;
/// The seconds a pitch stays shown after the sound stops.
pub const HOLD: f32 = 1.5;
/// The cents from the note within which it is in tune.
pub const IN_TUNE: f32 = 10.0;
/// The cents from the note within which it is only a bit off.
pub const CLOSE: f32 = 30.0;

/// What the tuner reads the pitch against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Against {
    /// The closest note.
    Closest,
    /// The closest open string of the tuning, in the settings.
    Strings,
    /// The note the game waits for, in a drill.
    Target,
}

#[derive(Component)]
pub struct TunerView {
    pub against: Against,
}

/// How far a pitch is from the note to play, a semitone at most, in cents (negative: flat).
/// The octave is forgiven as the drills do, the low strings are often heard an octave off.
pub fn cents_from(pitch: f32, target: i32) -> Option<f32> {
    let diff = pitch - target as f32;
    let diff = diff - 12.0 * (diff / 12.0).round();
    (diff.abs() <= 1.0).then_some(diff * 100.0)
}

/// How a pitch sits against the note to play: a short direction to correct it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Guide {
    InTune,
    /// A bit sharp or flat: `sharp` is true when above the note.
    Close {
        sharp: bool,
    },
    /// Clearly off, up to a semitone.
    Off {
        sharp: bool,
    },
}

impl Guide {
    pub fn of(cents: f32) -> Guide {
        let sharp = cents > 0.0;
        if cents.abs() <= IN_TUNE {
            Guide::InTune
        } else if cents.abs() <= CLOSE {
            Guide::Close { sharp }
        } else {
            Guide::Off { sharp }
        }
    }

    /// The words for the player: where the pitch is and which way to go.
    pub fn words(self) -> &'static str {
        match self {
            Guide::InTune => "in tune",
            Guide::Close { sharp: true } => "a bit sharp, a little lower",
            Guide::Close { sharp: false } => "a bit flat, a little higher",
            Guide::Off { sharp: true } => "sharp, lower",
            Guide::Off { sharp: false } => "flat, higher",
        }
    }

    pub fn color(self) -> Color {
        match self {
            Guide::InTune => colors::ok(),
            Guide::Close { .. } => colors::accent(),
            Guide::Off { .. } => colors::bad(),
        }
    }
}

#[derive(Component)]
struct TunerNote;

#[derive(Component)]
struct TunerDetail;

#[derive(Component)]
struct TunerNeedle;

/// An arrow around the note heard in a drill: `sharp` on the left (go down), flat on the right
/// (go up), `step` 0 the closest to the note.
#[derive(Component, Clone, Copy)]
struct TunerArrow {
    sharp: bool,
    step: u8,
}

/// The arrows lit for a pitch `cents` from the note to play: none in tune, one a bit off, two up
/// to a semitone, three further; on the side that points the way to go.
pub fn arrows(cents: f32) -> (bool, u8) {
    let off = cents.abs();
    let lit = if off <= IN_TUNE {
        0
    } else if off <= CLOSE {
        1
    } else if off <= 100.0 {
        2
    } else {
        3
    };
    (cents > 0.0 && lit > 0, lit)
}

pub struct TunerPlugin;

impl Plugin for TunerPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, update);
    }
}

pub fn spawn_tuner(parent: &mut ChildSpawnerCommands, fonts: &Fonts, against: Against) {
    parent
        .spawn((
            Node {
                width: px(260),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(6),
                padding: UiRect::all(px(10)),
                border_radius: BorderRadius::all(px(8)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(colors::panel()),
            TunerView { against },
            Pickable::IGNORE,
        ))
        .with_children(|t| {
            t.spawn((label("-", fonts.bold(30.0), colors::text()), TunerNote));
            t.spawn((
                Node { width: percent(100), height: px(24), border_radius: BorderRadius::all(px(4)), ..default() },
                BackgroundColor(colors::button()),
                Pickable::IGNORE,
            ))
            .with_children(|track| {
                // In tune in the middle, a tick every 10 cents.
                for cents in (-40..=40).step_by(10) {
                    let center = cents == 0;
                    track.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            left: percent(50.0 + cents as f32 / RANGE * 50.0),
                            margin: UiRect::left(px(if center { -1.5 } else { -0.5 })),
                            width: px(if center { 3.0 } else { 1.0 }),
                            height: percent(if center { 100.0 } else { 40.0 }),
                            top: percent(if center { 0.0 } else { 30.0 }),
                            ..default()
                        },
                        BackgroundColor(if center { colors::ok() } else { colors::dim().with_alpha(0.5) }),
                        Pickable::IGNORE,
                    ));
                }
                track.spawn((
                    Node {
                        position_type: PositionType::Absolute,
                        left: percent(50),
                        margin: UiRect::left(px(-3)),
                        width: px(6),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(3)),
                        display: Display::None,
                        ..default()
                    },
                    BackgroundColor(colors::accent()),
                    TunerNeedle,
                    Pickable::IGNORE,
                ));
            });
            // The frequency in the monospaced font: its digits change, its width does not.
            t.spawn((label("", fonts.mono(14.0), colors::dim()), TunerDetail));
        });
}

/// The tuner of a drill, in the middle of the screen: the note heard and its frequency between
/// three arrows a side, lit by how far it is from the note to play (see [`arrows`]). The drill
/// puts the note to play at its left; no words, the place says which is which.
pub fn spawn_arrow_tuner(parent: &mut ChildSpawnerCommands, fonts: &Fonts, size: f32) {
    parent
        .spawn((
            Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, column_gap: px(14), flex_shrink: 0.0, ..default() },
            TunerView { against: Against::Target },
            Pickable::IGNORE,
        ))
        .with_children(|t| {
            let arrow_side = |t: &mut ChildSpawnerCommands, sharp: bool| {
                t.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(2), ..default() }, Pickable::IGNORE)).with_children(|side| {
                    // From the outside in: the step 0 is next to the note.
                    for k in 0..3u8 {
                        let step = if sharp { 2 - k } else { k };
                        side.spawn((label(if sharp { "‹" } else { "›" }, fonts.bold(size), colors::locked()), TunerArrow { sharp, step }));
                    }
                });
            };
            arrow_side(t, true);
            // The note and its frequency in a column of a fixed width, from its left: a sharp or
            // a flat adds to the right of the letter, nothing moves.
            t.spawn((
                Node { flex_direction: FlexDirection::Column, align_items: AlignItems::Start, width: px(size * 2.6), flex_shrink: 0.0, padding: UiRect::left(px(size * 0.2)), ..default() },
                Pickable::IGNORE,
            ))
                .with_children(|c| {
                    c.spawn((label("-", fonts.display(size), colors::dim()), TunerNote));
                    c.spawn((label("", fonts.mono(16.0), colors::dim()), TunerDetail));
                });
            arrow_side(t, false);
        });
}

/// What the tuner shows: the note aimed at, the cents from it, the detail line.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub note: String,
    pub cents: f32,
    pub detail: String,
}

/// The reading of a pitch (a fractional MIDI number): to the closest note, or to the closest
/// open string of `open`, numbered from the highest as the guitarists do.
pub fn read(pitch: f32, open: Option<&[i32]>) -> Reading {
    let hz = midi_to_hz(pitch);
    let heard = pitch.round() as i32;
    match open.filter(|o| !o.is_empty()) {
        None => {
            let cents = (pitch - heard as f32) * 100.0;
            Reading { note: midi_name(heard), cents, detail: format!("{hz:.1} Hz, {cents:+.0} cents") }
        }
        Some(open) => read_strings(pitch, open),
    }
}

/// The reading of a pitch against the note to play, in a drill: the note heard (the closest
/// one: A0, B0, C1), the needle at how far it is from the note to play (an octave forgiven, at
/// the end of the scale further than that), and the frequency, nothing more.
pub fn read_target(pitch: f32, target: i32) -> Reading {
    let hz = midi_to_hz(pitch);
    let diff = pitch - target as f32;
    let cents = 100.0 * (diff - 12.0 * (diff / 12.0).round());
    Reading { note: midi_name(pitch.round() as i32), cents, detail: format!("{hz:>7.2} Hz") }
}

/// To the closest open string, numbered from the highest as the guitarists do.
fn read_strings(pitch: f32, open: &[i32]) -> Reading {
    let hz = midi_to_hz(pitch);
    let heard = pitch.round() as i32;
    let (string, &target) =
        open.iter().enumerate().min_by(|a, b| (pitch - *a.1 as f32).abs().total_cmp(&(pitch - *b.1 as f32).abs())).expect("strings");
    let cents = (pitch - target as f32) * 100.0;
    let advice = if cents.abs() <= 5.0 {
        "in tune"
    } else if cents < 0.0 {
        "tune up"
    } else {
        "tune down"
    };
    Reading {
        note: format!("String {}: {}", open.len() - string, midi_name(target)),
        cents,
        detail: format!("Heard {} at {hz:.1} Hz, {cents:+.0} cents: {advice}", midi_name(heard)),
    }
}

#[allow(clippy::too_many_arguments)]
fn update(
    mic: Res<Mic>,
    settings: Res<Settings>,
    expected: Res<Expected>,
    time: Res<Time<Real>>,
    mut smoothed: Local<Option<f32>>,
    mut heard_at: Local<f32>,
    views: Query<&TunerView>,
    mut notes: Query<(&mut Text, &mut TextColor), (With<TunerNote>, Without<TunerDetail>)>,
    mut details: Query<&mut Text, (With<TunerDetail>, Without<TunerNote>)>,
    mut needles: Query<(&mut Node, &mut BackgroundColor), With<TunerNeedle>>,
    mut arrow_texts: Query<(&TunerArrow, &mut TextColor), (Without<TunerNote>, Without<TunerDetail>)>,
) {
    // The tuner of a drill first: the one of the settings stays in its hidden panel.
    let Some(view) = views.iter().find(|v| v.against == Against::Target).or_else(|| views.iter().next()) else {
        *smoothed = None;
        return;
    };
    let now = time.elapsed_secs();
    // A light smoothing of the needle, reset on another note.
    if let Some(pitch) = mic.pitch {
        *smoothed = Some(match *smoothed {
            Some(s) if (s - pitch).abs() < 0.5 => s + 0.35 * (pitch - s),
            _ => pitch,
        });
        *heard_at = now;
    } else if now - *heard_at > HOLD {
        *smoothed = None;
    }
    let open = settings.instrument().open;
    let reading = smoothed.map(|p| match (view.against, expected.midi) {
        (Against::Strings, _) => read(p, Some(open.as_slice())),
        (Against::Target, Some(target)) => read_target(p, target),
        _ => read(p, None),
    });
    let fresh = mic.pitch.is_some();
    let (note, detail, color) = match (&reading, &mic.status) {
        (Some(r), _) => {
            let color = Guide::of(r.cents).color();
            (r.note.clone(), r.detail.clone(), if fresh { color } else { color.with_alpha(0.5) })
        }
        // In a drill the note to play beside it says enough.
        (None, MicStatus::Listening) if view.against == Against::Target => ("-".into(), String::new(), colors::dim()),
        (None, MicStatus::Listening) => ("-".into(), "Play a note".into(), colors::dim()),
        (None, status) => ("-".into(), status.describe(), colors::dim()),
    };
    for (mut text, mut text_color) in &mut notes {
        if text.0 != note {
            text.0 = note.clone();
        }
        text_color.0 = match &reading {
            // In tune on the arrows: the green of a note played right.
            Some(r) if view.against == Against::Target && Guide::of(r.cents) == Guide::InTune => colors::correct(),
            Some(_) => colors::text(),
            None => colors::dim(),
        };
    }
    let (sharp, lit) = reading.as_ref().map_or((false, 0), |r| arrows(r.cents));
    for (arrow, mut text_color) in &mut arrow_texts {
        let on = arrow.sharp == sharp && arrow.step < lit;
        let wanted = match (on, lit) {
            (false, _) => colors::locked(),
            (true, 1) => colors::retouched(),
            (true, _) => colors::bad(),
        };
        let wanted = if fresh { wanted } else { wanted.with_alpha(0.5) };
        if text_color.0 != wanted {
            text_color.0 = wanted;
        }
    }
    for mut text in &mut details {
        if text.0 != detail {
            text.0 = detail.clone();
        }
    }
    for (mut node, mut bg) in &mut needles {
        match &reading {
            Some(r) => {
                node.display = Display::Flex;
                node.left = percent(50.0 + r.cents.clamp(-RANGE, RANGE) / RANGE * 50.0);
                bg.0 = color;
            }
            None => node.display = Display::None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn readings() {
        let a = read(45.12, None);
        assert_eq!(a.note, "A2");
        assert!((a.cents - 12.0).abs() < 0.01);
        assert!(a.detail.starts_with("110.8 Hz"));
        // A 5-string bass with the low string down to A0, the B still there: tune down.
        let open = [21, 28, 33, 38, 43];
        let b = read(23.0, Some(&open));
        assert_eq!(b.note, "String 5: A0");
        assert!((b.cents - 200.0).abs() < 0.01);
        assert!(b.detail.contains("tune down"));
        assert_eq!(read(27.6, Some(&open)).note, "String 4: E1");
        assert!(read(27.6, Some(&open)).detail.contains("tune up"));
        assert!(read(42.98, Some(&open)).detail.contains("in tune"));
    }

    #[test]
    fn the_arrows_point_the_way() {
        assert_eq!(arrows(4.0), (false, 0));
        // A bit flat: one arrow on the right, go up.
        assert_eq!(arrows(-20.0), (false, 1));
        assert_eq!(arrows(60.0), (true, 2));
        // Another note, two semitones up: all three on the left.
        assert_eq!(arrows(200.0), (true, 3));
    }

    #[test]
    fn against_the_target() {
        // A note a little sharp: the note heard, the needle at the cents, the frequency only.
        let r = read_target(45.2, 45);
        assert_eq!(r.note, "A2");
        assert!((r.cents - 20.0).abs() < 0.01);
        assert_eq!(r.detail, format!("{:>7.2} Hz", midi_to_hz(45.2)));
        assert_eq!(Guide::of(-20.0), Guide::Close { sharp: false });
        assert_eq!(Guide::of(-20.0).words(), "a bit flat, a little higher");
        assert_eq!(Guide::of(4.0), Guide::InTune);
        // An octave off is forgiven, as the drills do; two semitones off is another note.
        assert!((cents_from(57.1, 45).expect("an octave up") - 10.0).abs() < 0.01);
        assert_eq!(cents_from(47.0, 45), None);
        // Another note: its name, the needle at the end of the scale.
        assert_eq!(read_target(47.0, 45).note, "B2");
        assert!((read_target(47.0, 45).cents - 200.0).abs() < 0.01);
    }
}
