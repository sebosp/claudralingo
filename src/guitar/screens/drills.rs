//! The drills and the scales are lessons of the guitar menu now, on the path of the typing (see
//! [`crate::guitar::screens::menu`]); the old pages lead there. What stays here: the exercise
//! chosen, and the pips of a tier for the songs.
use bevy::prelude::*;

use crate::guitar::tempo::Tier;
use crate::guitar::ui::{Screen, colors};

/// The exercise to play, by its key.
#[derive(Resource, Default, Clone)]
pub struct SelectedLevel(pub String);

pub struct DrillsPlugin;

impl Plugin for DrillsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SelectedLevel>()
            .add_systems(OnEnter(Screen::Drills), to_menu)
            .add_systems(OnEnter(Screen::Scales), to_menu);
    }
}

fn to_menu(mut next: ResMut<NextState<Screen>>) {
    next.set(Screen::Menu);
}

/// The tier as rank pips: one to four diamonds, in the text color, no hue that a finger has.
pub fn spawn_tier_pips(parent: &mut ChildSpawnerCommands, tier: Tier) {
    let rank = Tier::ALL.iter().position(|t| *t == tier).unwrap_or(0) + 1;
    parent.spawn((Node { flex_direction: FlexDirection::Row, column_gap: px(3), ..default() }, Pickable::IGNORE)).with_children(|pips| {
        for n in 0..Tier::ALL.len() {
            let lit = n < rank;
            pips.spawn((
                Node { width: px(6), height: px(6), border: UiRect::all(px(1)), ..default() },
                BackgroundColor(if lit { colors::text() } else { Color::NONE }),
                BorderColor::all(colors::text().with_alpha(if lit { 1.0 } else { 0.45 })),
                UiTransform { rotation: Rot2::degrees(45.0), ..default() },
                Pickable::IGNORE,
            ));
        }
    });
}
