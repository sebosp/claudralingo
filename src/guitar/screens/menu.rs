//! The main menu of the guitar: the tuning of the instrument drawn as its strings, then the
//! lessons on the path of the touch typing, drawn by the same code ([`crate::ui::spawn_section`])
//! from the same data ([`crate::lessons::guitar_sections`]): a row of drills or of the scale is
//! a section, an exercise a tile with its grade. The games without lessons (the songs, Learn
//! notes, Find them all) are the last section, as the exercises of the typing; the statistics
//! and the help are in the top bar, the scale in the settings.
use bevy::feathers::theme::UiTheme;
use bevy::prelude::*;

use crate::guitar::music::{TuningPreset, learning_order};
use crate::guitar::progress::{InstrumentProgress, Progress};
use crate::guitar::screens::drills::SelectedLevel;
use crate::guitar::settings::Settings;
use crate::guitar::ui::{Fonts, ReturnTo, Screen, colors, label, screen_root, scroll_area, size, spawn_top_bar};
use crate::lessons::{Go, Lesson, Section, Status};

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(Screen::Menu), spawn);
    }
}

/// The widest the path gets, as the lessons panel of the typing.
const COLUMN: f32 = 860.0;

/// The games without lessons, their screens in the order of [`Go::GuitarGame`].
const GAMES: [(&str, Screen); 3] = [("Songs", Screen::Songs), ("Learn notes", Screen::Learn), ("Find them all", Screen::Find)];

#[allow(clippy::too_many_arguments)]
fn spawn(
    mut commands: Commands,
    fonts: Res<Fonts>,
    settings: Res<Settings>,
    progress: Res<Progress>,
    app_progress: Res<crate::progress::Progress>,
    selected: Res<SelectedLevel>,
    theme: Res<UiTheme>,
    asset_server: Res<AssetServer>,
) {
    let fonts = &*fonts;
    let instrument = settings.instrument();
    let record = progress.get(&instrument.key()).cloned().unwrap_or_default();
    let title = format!("{} Exercises", settings.instrument.name());
    let tuning = match TuningPreset::matching(&settings.tuning) {
        Some(TuningPreset::Standard) => "standard tuning".to_string(),
        Some(preset) => format!("{} tuning", preset.name().to_lowercase()),
        None => "a custom tuning".to_string(),
    };
    let caption = format!("{}, {} strings in {tuning}, {} frets", settings.instrument.name(), settings.strings, settings.frets);
    let mut path = Entity::PLACEHOLDER;
    commands.spawn(screen_root(Screen::Menu)).with_children(|root| {
        spawn_top_bar(root, &title, Screen::Menu, fonts);
        root.spawn(scroll_area()).observe(crate::guitar::ui::scroll_on_wheel).observe(crate::guitar::ui::scroll_on_drag).with_children(|list| {
            list.spawn(Node { width: percent(100), max_width: px(COLUMN), flex_direction: FlexDirection::Column, row_gap: px(4), ..default() })
                .with_children(|column| {
                    spawn_strings(column, &instrument, fonts);
                    column.spawn((Node { margin: UiRect::bottom(px(10)), ..default() }, children![label(caption, fonts.text(size::TEXT), colors::dim())]));
                    path = column.spawn(Node { flex_direction: FlexDirection::Column, row_gap: px(4), ..default() }).id();
                });
        });
    });
    let catalog = settings.catalog();
    let mut sections = crate::lessons::guitar_sections(&catalog, &record, &selected.0, app_progress.lock_lessons);
    sections.push(games_section(&settings, &record));
    // The ring starts on the exercise played last, else on the first one not passed.
    let start = sections
        .iter()
        .flat_map(|s| &s.lessons)
        .find(|l| l.current)
        .or_else(|| sections.iter().flat_map(|s| &s.lessons).find(|l| matches!(l.status, Status::NotYet | Status::Below(_))))
        .map(|l| l.go);
    let font = |size: f32| TextFont {
        font: bevy::text::FontSource::Handle(asset_server.load(bevy::feathers::constants::fonts::REGULAR)),
        font_size: FontSize::Px(size),
        ..default()
    };
    let plain = font(15.0);
    let last = sections.len().saturating_sub(1);
    for (k, section) in sections.iter().enumerate() {
        crate::ui::spawn_section(&mut commands, path, section, k == last, start, (&theme, &font, &plain), crate::ui::Panel::Guitar, &choose);
    }
}

/// The songs, Learn notes and Find them all, with where the player is in them.
fn games_section(settings: &Settings, record: &InstrumentProgress) -> Section {
    let learned = {
        let total = learning_order(&settings.instrument(), settings.accidentals).len();
        Status::Reading(format!("{} of {total} notes", record.learned.min(total)))
    };
    let found = record.finding.values().filter(|n| n.correct > 0).count();
    let finding = if found == 0 { Status::NotYet } else { Status::Reading(format!("{found} notes found")) };
    let statuses = [Status::NotYet, learned, finding];
    Section {
        name: "Exercises".into(),
        lessons: GAMES
            .iter()
            .zip(statuses)
            .enumerate()
            .map(|(i, ((name, _), status))| Lesson { title: name.to_string(), cjk: None, status, current: false, go: Go::GuitarGame(i as u8) })
            .collect(),
        scored: false,
    }
}

/// A click on a guitar lesson: the drill opens (a lesson ahead opens with it when the lessons are
/// not locked), or the game.
fn choose(commands: &mut Commands, tile: Entity, lesson: &Lesson) {
    let go = lesson.go;
    let locked = matches!(lesson.status, Status::Ahead { locked: true, .. });
    let ahead = matches!(lesson.status, Status::Ahead { .. });
    commands.entity(tile).observe(
        move |_: On<crate::nav::Chosen>,
              settings: Res<Settings>,
              mut progress: ResMut<Progress>,
              mut selected: ResMut<SelectedLevel>,
              mut back: ResMut<ReturnTo>,
              mut next: ResMut<NextState<Screen>>| {
            if locked {
                return;
            }
            match go {
                Go::Guitar(index) => {
                    let Some(exercise) = settings.catalog().exercises().nth(index).cloned() else { return };
                    if ahead {
                        progress.of(&settings.instrument().key()).unlocked.insert(exercise.key.clone());
                        progress.save();
                    }
                    selected.0 = exercise.key;
                    back.0 = Screen::Menu;
                    next.set(Screen::Drill);
                }
                Go::GuitarGame(game) => {
                    if let Some((_, screen)) = GAMES.get(game as usize) {
                        next.set(*screen);
                    }
                }
                _ => {}
            }
        },
    );
}

/// The open strings, the highest on top as on the fretboard and in the tablature: their names,
/// and lines as thick as the strings.
fn spawn_strings(column: &mut ChildSpawnerCommands, instrument: &crate::guitar::music::Instrument, fonts: &Fonts) {
    let strings = instrument.strings();
    column.spawn(Node { flex_direction: FlexDirection::Column, padding: UiRect::vertical(px(6)), ..default() }).with_children(|s| {
        for string in (0..strings).rev() {
            let thickness = 1.0 + (strings - 1 - string) as f32 * 0.45;
            s.spawn(Node { flex_direction: FlexDirection::Row, align_items: AlignItems::Center, height: px(16), ..default() }).with_children(|row| {
                row.spawn((Node { width: px(28), ..default() }, children![label(instrument.string_label(string), fonts.display(size::TEXT), colors::accent())]));
                row.spawn((Node { flex_grow: 1.0, height: px(thickness), ..default() }, BackgroundColor(crate::guitar::ui::colors::STRING.with_alpha(0.75))));
            });
        }
    });
}
