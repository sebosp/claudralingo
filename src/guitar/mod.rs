//! The guitar mode: finger drills, scales, songs and note reading for the guitar and the bass,
//! checked by listening to the instrument. Imported from the guitar-exercises repository with
//! its history, see `docs/guitar/`.
#![allow(clippy::type_complexity)]
use bevy::prelude::*;

pub mod audio;
pub mod diagram;
pub mod drills;
pub mod exercises;
pub mod fretboard;
pub mod learn;
pub mod library;
pub mod metronome;
pub mod music;
pub mod pitch;
pub mod practice;
pub mod progress;
pub mod scales;
pub mod screens;
pub mod settings;
pub mod shapes;
pub mod song;
pub mod staff;
pub mod storage;
pub mod tempo;
pub mod theme;
pub mod tuner;
pub mod ui;

/// The main menu of claudralingo opened the guitar: its menu.
fn open(panel: Res<crate::ui::Panel>, screen: Res<State<ui::Screen>>, mut next: ResMut<NextState<ui::Screen>>) {
    if panel.is_changed() && *panel == crate::ui::Panel::Guitar && *screen.get() == ui::Screen::Away {
        next.set(ui::Screen::Menu);
    }
}

/// The settings and the progress of the guitar, into claudralingo's progress, saved when the
/// guitar asked for it, see [`storage::take_save_wanted`].
fn mirror(settings: Res<settings::Settings>, guitar: Res<progress::Progress>, mut progress: ResMut<crate::progress::Progress>) {
    if settings.is_changed() || guitar.is_changed() {
        progress.guitar_settings = Some(settings.clone());
        progress.guitar = Some(guitar.clone());
    }
    if storage::take_save_wanted() {
        progress.save();
    }
}

/// The guitar was left (Back or Escape on its menu): the main menu of claudralingo.
fn close(mut panel: ResMut<crate::ui::Panel>) {
    if *panel == crate::ui::Panel::Guitar {
        *panel = crate::ui::Panel::Home;
    }
}

/// For the screenshot harness: `CLAUDRALINGO_GUITAR=<screen>` opens the guitar at the 50th
/// frame (menu, drills, scales, songs, drill, learn, find, shapes, settings, stats or help).
fn harness_open(mut frame: Local<u32>, mut panel: ResMut<crate::ui::Panel>, mut next: ResMut<NextState<ui::Screen>>, mut settings: ResMut<settings::Settings>) {
    *frame += 1;
    // No microphone in the screenshot harness, whatever the screen.
    if *frame == 1 && std::env::var_os("CLAUDRALINGO_SCREENSHOT").is_some() && settings.microphone {
        settings.microphone = false;
    }
    let Ok(wanted) = std::env::var("CLAUDRALINGO_GUITAR") else {
        return;
    };
    if *frame == 50 {
        *panel = crate::ui::Panel::Guitar;
    } else if *frame == 56 {
        use ui::Screen;
        next.set(match wanted.as_str() {
            "drills" => Screen::Drills,
            "scales" => Screen::Scales,
            "songs" => Screen::Songs,
            "drill" => Screen::Drill,
            "learn" => Screen::Learn,
            "find" => Screen::Find,
            "shapes" => Screen::FindTutorial,
            "stats" => Screen::Stats,
            "help" => Screen::Help,
            _ => Screen::Menu,
        });
    }
}

pub struct GuitarPlugin;

impl Plugin for GuitarPlugin {
    fn build(&self, app: &mut App) {
        // The settings and the progress live in claudralingo's progress file; before the first
        // save there, the files of the old guitar-exercises app.
        let saved = crate::progress::Progress::load();
        let settings = saved.guitar_settings.map_or_else(settings::Settings::load, |mut s| {
            s.sanitize();
            s
        });
        let progress = saved.guitar.unwrap_or_else(progress::Progress::load);
        app.insert_resource(settings).insert_resource(progress).add_systems(Update, (open, harness_open, mirror))
            .add_systems(OnEnter(ui::Screen::Away), close)
            .add_plugins((
            ui::UiPlugin,
            audio::AudioInputPlugin,
            metronome::MetronomePlugin,
            tuner::TunerPlugin,
            practice::PracticePlugin,
            library::LibraryPlugin,
            fretboard::FretboardPlugin,
            screens::ScreensPlugin,
        ));
    }
}
