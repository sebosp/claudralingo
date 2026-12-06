//! The frame rate follows what is on the screen: the app draws every frame only while something
//! moves on its own, at the pace of the screen (a game of Survivor, the guitar listening to the microphone with its
//! metronome: a note counts after three analyses in a row, one a frame, so fewer frames would
//! hear it later); on the menus, the lists, the settings and while typing it waits for an input, a
//! key or the mouse wakes it at once, and draws at most [`IDLE_FPS`] frames a second for the
//! small animations. In the background it nearly sleeps. Without this a menu left open kept a
//! laptop's fans going (2026-11-19).
use std::time::Duration;

use bevy::prelude::*;
use bevy::winit::{UpdateMode, WinitSettings};

/// The frames a second at most while nothing moves on its own.
pub const IDLE_FPS: f64 = 30.0;

pub struct PacingPlugin;

impl Plugin for PacingPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(idle_settings()).add_systems(Last, pace);
    }
}

fn idle_settings() -> WinitSettings {
    WinitSettings {
        focused_mode: UpdateMode::reactive(Duration::from_secs_f64(1.0 / IDLE_FPS)),
        unfocused_mode: UpdateMode::reactive_low_power(Duration::from_millis(500)),
    }
}

fn busy_settings() -> WinitSettings {
    WinitSettings {
        // Every frame, at the pace of the screen: a reactive wait of 1/60 s plus the wait for
        // the vertical sync came out at 30 frames (2026-11-19, `mic.log`), the notes later.
        focused_mode: UpdateMode::Continuous,
        // The instrument is played with the window behind another one at times.
        unfocused_mode: UpdateMode::reactive(Duration::from_secs_f64(1.0 / IDLE_FPS)),
    }
}

/// Every frame while a game runs or the guitar listens, else on input.
fn pace(panel: Res<crate::ui::Panel>, screen: Option<Res<State<crate::guitar::ui::Screen>>>, mut settings: ResMut<WinitSettings>) {
    let busy = *panel == crate::ui::Panel::Survivor || screen.is_some_and(|s| s.get().listens());
    let wanted = if busy { busy_settings() } else { idle_settings() };
    if settings.focused_mode != wanted.focused_mode || settings.unfocused_mode != wanted.unfocused_mode {
        *settings = wanted;
    }
}
