//! Claudralingo: a touch typing tutor, the Chinese hanzi calligraphy comes later.
use bevy::feathers::FeathersPlugins;
use bevy::prelude::*;

pub mod background;
pub mod books;
pub mod course;
pub mod dictionary;
pub mod difficulty;
pub mod drills;
pub mod effects;
pub mod game;
pub mod guitar;
pub mod hands;
pub mod hanzi;
pub mod history;
pub mod home;
pub mod icons;
pub mod keyboard;
pub mod klavaro;
pub mod layout;
pub mod lessons;
pub mod nav;
pub mod pacing;
pub mod pasted;
pub mod penmanship;
pub mod print;
pub mod progress;
#[cfg(not(target_arch = "wasm32"))]
pub mod saves;
pub mod prompt;
pub mod language;
pub mod quotes;
pub mod shortcuts;
pub mod sounds;
pub mod stats;
pub mod survivor;
pub mod theme;
pub mod translate;
pub mod ui;
pub mod usage;
pub mod vocab;
pub mod matching;
pub mod zmk;
pub mod zoom;

pub struct ClaudralingoPlugin;

impl Plugin for ClaudralingoPlugin {
    fn build(&self, app: &mut App) {
        // A command on an entity gone (a text replaced in the same frame) is a warning in the
        // log, not the end of the app: an arrow at the end of a book part closed it (2026-11-22).
        #[cfg(not(debug_assertions))]
        app.set_error_handler(bevy::ecs::error::warn);
        app.add_plugins((
            FeathersPlugins,
            theme::ThemePlugin,
            game::GamePlugin,
            ui::UiPlugin,
            prompt::PromptPlugin,
            keyboard::KeyboardPlugin,
            hands::HandsPlugin,
            effects::EffectsPlugin,
            shortcuts::ShortcutsPlugin,
            background::BackgroundPlugin,
            zoom::ZoomPlugin,
            (hanzi::HanziPlugin, penmanship::PenmanshipPlugin, icons::IconsPlugin, print::PrintPlugin),
            stats::StatsPlugin,
            (home::HomePlugin, history::HistoryPlugin, nav::NavPlugin, pacing::PacingPlugin),
            (sounds::SoundsPlugin, survivor::SurvivorPlugin, guitar::GuitarPlugin, translate::TranslatePlugin, usage::UsagePlugin, vocab::VocabPlugin, matching::MatchingPlugin),
        ))
        .add_systems(PreUpdate, difficulty::follow);
    }
}
